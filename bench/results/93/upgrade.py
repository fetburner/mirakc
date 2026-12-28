#!/usr/bin/env python3
"""Upgrades the database of the baseline with the PoC, and kills the PoC while it upgrades.

    upgrade.py <baseline> <poc> [--kills N]

A JSON object is written to the standard output.
"""

import argparse
import json
import os
import random
import shutil
import signal
import sqlite3
import statistics
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [
    str(HERE), str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")
]

import generate  # noqa: E402
import measure  # noqa: E402
import run  # noqa: E402


def check(root):
    db = sqlite3.connect(root / "cache" / "epg.sqlite3")
    try:
        return (
            db.execute("PRAGMA user_version").fetchone()[0],
            db.execute("PRAGMA integrity_check").fetchone()[0],
            len(db.execute("PRAGMA foreign_key_check").fetchall()),
            db.execute("SELECT count(*) FROM segments").fetchone()[0],
            db.execute("SELECT count(*) FROM programs").fetchone()[0],
        )
    finally:
        db.close()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("poc", type=Path)
    parser.add_argument("--kills", type=int, default=20)
    parser.add_argument("--port", type=int, default=40995)
    args = parser.parse_args()
    baseline, poc = args.baseline.resolve(), args.poc.resolve()

    work = Path(tempfile.mkdtemp(prefix="mirakc-93u-"))
    root = work / "fixture"
    argv = ["--out", str(root), "--port", str(args.port), "--epg-cache"]
    expected = generate.generate(generate.parse_args(argv))["expected"]
    _, _, before = measure.start(baseline, root, expected, args.port)
    saved = work / "saved"
    shutil.copytree(root, saved)

    def restore():
        shutil.rmtree(root)
        shutil.copytree(saved, root)

    _, upgrade_ms, after = measure.start(poc, root, expected, args.port)
    result = {
        "upgrade_data_ready_ms": upgrade_ms,
        "same_responses": {path: before[path] == after[path] for path in measure.PATHS},
        "state": check(root),
    }

    rng = random.Random(1)
    failures, states_at_kill = [], []
    for i in range(args.kills):
        restore()
        server = run.Server(measure.server_args(poc), root, args.port)
        time.sleep(rng.uniform(0, upgrade_ms / 1000))
        os.killpg(server.pid, signal.SIGKILL)
        server.process.wait()
        server.stop()
        state = check(root)
        states_at_kill.append((state[0], state[4]))
        _, _, responses = measure.start(poc, root, expected, args.port)
        if check(root) != result["state"] or responses != after:
            failures.append({"kill": i, "state": state, "after": check(root)})
    result["kills"] = args.kills
    result["killed_at_version_3"] = sum(1 for v, _ in states_at_kill if v == 3)
    result["killed_with_some_programs"] = sum(
        1 for v, n in states_at_kill if v == 4 and 0 < n < result["state"][4]
    )
    result["failures"] = failures
    print(json.dumps(result))
    shutil.rmtree(work)


if __name__ == "__main__":
    main()
