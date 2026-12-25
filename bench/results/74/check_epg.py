#!/usr/bin/env python3
"""Checks that the EPG of the configuration C is the same as that of A' (mirakc #74).

usage: check_epg.py <bench dir of trial-sqlite> <mirakc of A'> <mirakc of C>

Both servers collect the same fixture, switch to the updated EIT and back, and are restarted
without the jobs, so that C loads the schedules from the database.  Then C is killed at random
times while it saves, and it has to start again with an intact database.
"""
import json
import os
import random
import shutil
import signal
import sqlite3
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import run  # noqa: E402

base_time = str(int(time.time() // 60) * 60000)
os.environ["RUST_LOG"] = "info"


def prepare(binary, port):
    workdir = Path(tempfile.mkdtemp())
    args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"),
                           "--schedules", "10", "--records", "100", "--port", str(port),
                           "--base-time", base_time])
    root = workdir / "root"
    expected = run.prepare(args, root)
    config = json.loads((root / "config.yml").read_text())
    config["jobs"]["update-schedules"]["schedule"] = "*/8 * * * * * *"
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    return args, root, expected


def programs(server):
    body = json.loads(server.request("GET", "/api/programs")[1])
    return sorted(body, key=lambda p: p["id"])


def observe(binary, port):
    args, root, expected = prepare(binary, port)
    seen = {}
    server = run.Server(args, root, port)
    try:
        run.wait_ready(server, expected, 60)
        # "Saved schedules" of the recording and of the EPG.
        epg = lambda n: server.wait_until(
            lambda: sum("mirakc_core::epg" in l and "Saved schedules" in l
                        for l in server.log_path.read_text(errors="replace").splitlines()) >= n, 120)
        epg(2)
        seen["collected"] = programs(server)
        (root / "use-updated-eit").touch()
        epg(4)
        seen["updated"] = programs(server)
    finally:
        server.stop()
    args.epg_fresh = True
    server = run.Server(args, root, port)
    try:
        run.wait_ready(server, expected, 60)
        time.sleep(2)
        seen["restarted"] = programs(server)
    finally:
        server.stop()
    return args, root, expected, seen


def main():
    *_, a = observe(sys.argv[2], 40991)
    args, root, expected, c = observe(sys.argv[3], 40992)
    for key in a:
        print(f"{key}: A' {len(a[key])} programs, C {len(c[key])} programs, "
              f"{'the same' if a[key] == c[key] else 'DIFFERENT'}")
    print("the updated EIT differs from the first one:", a["collected"] != a["updated"])

    db = root / "cache" / "epg.sqlite3"
    args.epg_fresh = False
    args.binary = sys.argv[3]
    random.seed(1)
    results = []
    flag = root / "use-updated-eit"
    for trial in range(20):
        flag.unlink() if flag.exists() else flag.touch()
        server = run.Server(args, root, 40992)
        # The startup job collects the other EIT and saves it.  Kill it around that.
        time.sleep(random.uniform(0.3, 1.2))
        os.killpg(server.pid, signal.SIGKILL)
        server.process.wait()
        log = server.log_path.read_text(errors="replace")
        saved = any("mirakc_core::epg" in l and "Saved schedules" in l for l in log.splitlines())
        server.cgroup.close()
        server.log.close()
        conn = sqlite3.connect(db)
        ok = conn.execute("PRAGMA integrity_check").fetchone()[0]
        rows = conn.execute("SELECT count(*) FROM segments").fetchone()[0]
        conn.close()
        results.append((saved, ok, rows, "Remove the database" in log))
    print("killed 20 times:", sum(not r[0] for r in results), "before 'Saved schedules',",
          "integrity", {r[1] for r in results}, "rows", sorted({r[2] for r in results}),
          "removed databases", sum(r[3] for r in results))
    args.epg_fresh = True
    server = run.Server(args, root, 40992)
    try:
        run.wait_ready(server, expected, 60)
        time.sleep(2)
        print("after the kills:", len(programs(server)), "programs")
    finally:
        server.stop()


main()
