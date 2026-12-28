#!/usr/bin/env python3
"""Fails and kills the writing of the services into the EPG database.

    faults.py <binary> [--kills N]

The names of all the services are changed before each start, so that the scan at the start has to
rewrite all the rows.  A JSON object is written to the standard output for each case.  It needs
strace.
"""

import argparse
import json
import os
import random
import shutil
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")]

import generate  # noqa: E402
import run  # noqa: E402


def rename(root, generation):
    for path in (root / "services").glob("*.json"):
        service = json.loads(path.read_text())
        service["name"] = f"{generation}-{service['sid']}"
        path.write_text(json.dumps(service))


def database(root):
    """The state of the database, which is opened after the recovery of the WAL."""
    db = sqlite3.connect(root / "cache" / "epg.sqlite3")
    try:
        names = [
            json.loads(data)["name"].split("-")[0]
            for (data,) in db.execute("SELECT data FROM services")
        ]
        return {
            "integrity": db.execute("PRAGMA integrity_check").fetchone()[0],
            "foreign_key_violations": len(db.execute("PRAGMA foreign_key_check").fetchall()),
            "generations": sorted(set(names)),
            "services": len(names),
            "segments": db.execute("SELECT count(*) FROM segments").fetchone()[0],
        }
    finally:
        db.close()


class Server:
    def __init__(self, binary, root, inject=None):
        argv = [str(binary), "-c", str(root / "config.yml")]
        if inject:
            path = root / "cache" / "epg.sqlite3"
            argv = [
                "strace", "-f", "-o", "/dev/null", "-P", str(path), "-P", f"{path}-wal",
                "-e", "trace=pwrite64", "-e", f"inject=pwrite64:error={inject}",
            ] + argv
        env = dict(os.environ, RUST_LOG="info")
        env.pop("MIRAKC_EPG_FRESH_PERIOD", None)
        self.log_path = root.parent / "mirakc.log"
        self.log = open(self.log_path, "wb")
        self.process = subprocess.Popen(
            argv, env=env, stdout=self.log, stderr=subprocess.STDOUT, start_new_session=True
        )

    def log_text(self):
        return self.log_path.read_text(errors="replace")

    def wait_log(self, text, timeout=60):
        deadline = time.monotonic() + timeout
        while text not in self.log_text():
            if self.process.poll() is not None or time.monotonic() > deadline:
                raise RuntimeError(f"not logged: {text}\n{self.log_text()[-3000:]}")
            time.sleep(0.01)

    def stop(self, how=signal.SIGTERM):
        if self.process.poll() is None:
            os.killpg(self.process.pid, how)
            try:
                self.process.wait(timeout=30)
            except subprocess.TimeoutExpired:
                os.killpg(self.process.pid, signal.SIGKILL)
                self.process.wait()
        self.log.close()


def served_generations(port):
    import urllib.request

    with urllib.request.urlopen(f"http://127.0.0.1:{port}/api/services", timeout=30) as response:
        return sorted({s["name"].split("-")[0] for s in json.load(response)})


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("--kills", type=int, default=30)
    parser.add_argument("--port", type=int, default=40994)
    args = parser.parse_args()
    binary = args.binary.resolve()

    work = Path(tempfile.mkdtemp(prefix="mirakc-93f-"))
    root = work / "fixture"
    argv = [
        "--out", str(root), "--port", str(args.port), "--records", "10", "--schedules", "10",
        "--epg-cache",
    ]
    generate.generate(generate.parse_args(argv))
    rename(root, "g0")
    server = Server(binary, root)
    try:
        server.wait_log('job="update-schedules" elapsed', 300)
    finally:
        server.stop()
    print(json.dumps({"case": "initial", "database": database(root)}), flush=True)

    for i, error in enumerate(["ENOSPC", "EIO"], 1):
        before = database(root)["generations"]
        rename(root, f"e{i}")
        server = Server(binary, root, inject=error)
        try:
            server.wait_log("Failed to save services")
            time.sleep(2)
            served = served_generations(args.port)
            alive = server.process.poll() is None
        finally:
            server.stop()
        failed = database(root)
        server = Server(binary, root)
        try:
            server.wait_log("Saved services")
            server.wait_log('job="scan-services" elapsed')
        finally:
            server.stop()
        print(json.dumps({
            "case": error, "alive": alive, "served": served, "before": before,
            "after_failure": failed, "after_restart": database(root),
        }), flush=True)

    # How long it takes from the start to the saving of the scanned services.
    rename(root, "t0")
    started = time.monotonic()
    server = Server(binary, root)
    try:
        server.wait_log('job="scan-services" elapsed')
        saved_after = time.monotonic() - started
    finally:
        server.stop()

    rng = random.Random(1)
    outcomes = {"old": 0, "new": 0, "mixed": 0, "broken": 0}
    previous = "t0"
    for i in range(args.kills):
        generation = f"k{i}"
        rename(root, generation)
        server = Server(binary, root)
        try:
            time.sleep(rng.uniform(0, saved_after * 1.2))
        finally:
            server.stop(signal.SIGKILL)
        state = database(root)
        if state["integrity"] != "ok" or state["foreign_key_violations"]:
            outcomes["broken"] += 1
        elif state["generations"] == [generation]:
            outcomes["new"] += 1
            previous = generation
        elif state["generations"] == [previous]:
            outcomes["old"] += 1
        else:
            outcomes["mixed"] += 1
    print(json.dumps({
        "case": "kill", "kills": args.kills, "saved_after_s": saved_after,
        "outcomes": outcomes, "database": database(root),
    }), flush=True)
    shutil.rmtree(work)


if __name__ == "__main__":
    main()
