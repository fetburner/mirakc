#!/usr/bin/env python3
"""Injects failures of the database of the EPG, and sees whether recording schedules are removed.

    faults.py <d3> <d11a>

One JSON object for each binary and scenario is written to the standard output.  Linux only.
"""

import argparse
import hashlib
import json
import os
import re
import shutil
import sqlite3
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")]

import generate  # noqa: E402
import run  # noqa: E402

PORT = 40990


class Fixture:
    def __init__(self, work, binary, importer):
        self.root = Path(work) / "fixture"
        self.binary = binary
        argv = ["--out", str(self.root), "--base-time", str(run.current_minute()),
                "--port", str(PORT), "--records", "10", "--schedules", "100", "--epg-cache"]
        self.expected = generate.generate(generate.parse_args(argv))["expected"]
        # The database is made by d3, which imports schedules.json.
        run.import_fixture(
            argparse.Namespace(binary=importer, port=PORT, timeout=120), self.root, self.expected)
        config = json.loads((self.root / "config.yml").read_text())
        config["jobs"]["update-schedules"]["schedule"] = "*/4 * * * * * *"
        (self.root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
        self.database = self.root / "cache" / "epg.sqlite3"
        self.server = None
        self.logs = ""

    def start(self):
        args = argparse.Namespace(binary=self.binary, memory_limit=None, epg_fresh=True)
        self.server = run.Server(args, self.root, PORT)
        self.server.wait_until(
            lambda: self.server.request("GET", "/api/version")[0] == 200, 60)

    def stop(self):
        self.server.stop()
        self.logs += self.log()
        self.server = None

    def log(self):
        text = self.server.log_path.read_text(errors="replace")
        return re.sub(r"\x1b\[[0-9;]*m", "", text)

    def collections(self):
        return sum(1 for line in self.log().splitlines()
                   if "Done" in line and 'job="update-schedules"' in line)

    def wait_collections(self, count=2):
        # A collection which is running now may have started before the last change.
        target = self.collections() + count + 1
        self.server.wait_until(lambda: self.collections() >= target, 60)

    def get(self, path):
        status, body = self.server.request("GET", path)
        assert status == 200, (path, status)
        return json.loads(body)

    def observe(self):
        programs = self.get("/api/programs")
        keys = sorted(programs, key=lambda p: p["id"])
        logs = self.logs + self.log()
        return {
            "programs": len(programs),
            "digest": hashlib.sha256(json.dumps(keys, sort_keys=True).encode()).hexdigest()[:12],
            "schedules": len(self.get("/api/recording/schedules")),
            "removed_from_epg": logs.count("Removed from EPG"),
        }

    def sql(self, statements):
        conn = sqlite3.connect(self.database, timeout=10)
        try:
            conn.executescript(statements)
        finally:
            conn.close()

    def use_partial_eit(self):
        """A collector which stops early: only the first quarter of the sections."""
        for name in ("eit", "eit-updated"):
            saved = self.root / f"{name}.saved"
            shutil.copytree(self.root / name, saved)
            for path in (self.root / name).glob("*.jsonl"):
                lines = path.read_text().splitlines(keepends=True)
                path.write_text("".join(lines[: len(lines) // 4]))

    def use_full_eit(self):
        for name in ("eit", "eit-updated"):
            shutil.rmtree(self.root / name)
            (self.root / f"{name}.saved").rename(self.root / name)

    def corrupt_database(self):
        for suffix in ("-wal", "-shm"):
            Path(f"{self.database}{suffix}").unlink(missing_ok=True)
        with open(self.database, "r+b") as f:
            f.write(b"\xff" * 4096)


TRIGGERS = [(table, event) for table in ("segments", "programs")
            for event in ("INSERT", "UPDATE", "DELETE")]


def fail_writes(fixture):
    fixture.sql("".join(
        f"CREATE TRIGGER fail_{table}_{event} BEFORE {event} ON {table} "
        "BEGIN SELECT RAISE(ABORT, 'injected'); END;" for table, event in TRIGGERS))


def allow_writes(fixture):
    fixture.sql("".join(f"DROP TRIGGER fail_{table}_{event};" for table, event in TRIGGERS))


def save_failure(f, step):
    fail_writes(f)
    (f.root / "use-updated-eit").touch()
    f.wait_collections()
    step("while_failing")
    allow_writes(f)
    f.wait_collections()
    step("recovered")


def restart_while_failing(f, step):
    fail_writes(f)
    (f.root / "use-updated-eit").touch()
    f.wait_collections()
    step("while_failing")
    f.stop()
    f.start()
    step("restarted")
    allow_writes(f)
    f.wait_collections()
    step("recovered")


def changed(f, step):
    (f.root / "use-updated-eit").touch()
    f.wait_collections()
    step("changed")


def partial(f, step):
    f.use_partial_eit()
    (f.root / "use-updated-eit").touch()
    f.wait_collections()
    step("partial")
    f.use_full_eit()
    f.wait_collections()
    step("full")


def broken_rows_partial(f, step):
    f.use_partial_eit()
    f.sql("UPDATE segments SET data = 'broken';")
    f.wait_collections()
    step("partial")
    f.use_full_eit()
    f.wait_collections()
    step("full")


def corrupted(f, step):
    f.stop()
    f.corrupt_database()
    # As on an installation which has never had the JSON file.
    (f.root / "cache" / "schedules.json").unlink()
    f.start()
    step("restarted")
    f.wait_collections()
    step("collected")


def corrupted_partial(f, step):
    f.stop()
    f.corrupt_database()
    (f.root / "cache" / "schedules.json").unlink()
    f.use_partial_eit()
    f.start()
    f.wait_collections()
    step("partial")
    f.use_full_eit()
    f.wait_collections()
    step("full")


SCENARIOS = [changed, save_failure, restart_while_failing, partial, broken_rows_partial,
             corrupted, corrupted_partial]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("d3", type=Path)
    parser.add_argument("d11a", type=Path)
    parser.add_argument("--scenarios")
    args = parser.parse_args()
    importer = str(args.d3.resolve())
    for scenario in SCENARIOS:
        if args.scenarios and scenario.__name__ not in args.scenarios.split(","):
            continue
        for name, binary in (("d3", args.d3), ("d11a", args.d11a)):
            with tempfile.TemporaryDirectory(prefix="mirakc-117-") as work:
                fixture = Fixture(work, str(binary.resolve()), importer)

                def step(label):
                    print(json.dumps({"scenario": scenario.__name__, "config": name,
                                      "step": label, **fixture.observe()}), flush=True)

                fixture.start()
                try:
                    fixture.wait_collections(1)
                    step("before")
                    scenario(fixture, step)
                finally:
                    if fixture.server:
                        fixture.stop()


if __name__ == "__main__":
    main()
