#!/usr/bin/env python3
"""Runs `bench/harness/recording.py` with external readers of the database of the EPG (#119).

    READERS=8 recording.py <the arguments of bench/harness/recording.py, with --workdir>

With `READERS`, that many processes read all the programs again and again, and another keeps a read
transaction open.  Without it, it's the same as the harness, as the control.
"""

import json
import os
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "harness"))
sys.path.insert(0, str(HERE.parents[1] / "fixtures"))

# This file has the same name as the harness, which is loaded by its path.
import importlib.util  # noqa: E402

spec = importlib.util.spec_from_file_location(
    "harness_recording", HERE.parents[1] / "harness" / "recording.py")
harness = importlib.util.module_from_spec(spec)
spec.loader.exec_module(harness)

# It connects again after an error, because the server stops and starts between the runs.
READER = """
import sqlite3, sys, signal, time
counts = {"reads": 0, "errors": 0}
def stop(*_):
    print(counts["reads"], counts["errors"], flush=True)
    sys.exit(0)
signal.signal(signal.SIGTERM, stop)
hold = sys.argv[2] == "hold"
while True:
    try:
        conn = sqlite3.connect("file:%s?mode=ro" % sys.argv[1], uri=True, isolation_level=None)
        if hold:
            conn.execute("BEGIN")
        while True:
            rows = conn.execute("SELECT api FROM programs").fetchall()
            counts["reads"] += 1
            if hold:
                time.sleep(3600)
    except sqlite3.Error:
        counts["errors"] += 1
        time.sleep(0.5)
"""


def watch(workdir, count, stopped, processes):
    while not stopped.is_set():
        found = list(workdir.glob("mirakc-rec-*/fixture/cache/epg.sqlite3"))
        # The fixture is imported first.  The readers start after it has the programs.
        if found and found[0].stat().st_size > 10_000_000:
            for mode in ["loop"] * count + ["hold"]:
                processes.append(subprocess.Popen(
                    [sys.executable, "-I", "-c", READER, str(found[0]), mode],
                    stdout=subprocess.PIPE, text=True))
            return
        time.sleep(0.5)


def main():
    count = int(os.environ.get("READERS", "0"))
    workdir = Path(sys.argv[sys.argv.index("--workdir") + 1])
    stopped, processes = threading.Event(), []
    if count:
        threading.Thread(target=watch, args=(workdir, count, stopped, processes), daemon=True).start()
    try:
        harness.main()
    finally:
        stopped.set()
        results = []
        for process in processes:
            process.terminate()
            reads, errors = process.communicate()[0].split()
            results.append({"reads": int(reads), "errors": int(errors)})
        if count:
            print(json.dumps({"readers": count, "results": results}), file=sys.stderr)


if __name__ == "__main__":
    main()
