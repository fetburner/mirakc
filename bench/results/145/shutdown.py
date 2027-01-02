#!/usr/bin/env python3
"""Whether mirakc stops on SIGTERM while requests keep arriving (#145).

    shutdown.py <importer> main=<mirakc> one=<mirakc> d3=<mirakc>

`main` reads the JSON files of the fixture.  `one` and `d3` are D11a with 1 and 4 connections, whose
database <importer> makes.  One JSON object for each is written to the standard output.
"""

import argparse
import json
import multiprocessing
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import load  # noqa: E402


def exited(process, timeout):
    try:
        process.wait(timeout=timeout)
        return True
    except subprocess.TimeoutExpired:
        return False


def probe(config, binary, importer):
    work = Path(tempfile.mkdtemp(prefix="mirakc-145-"))
    try:
        if config == "main":
            root = work / "fixture"
            argv = ["--out", str(root), "--base-time", str(int(time.time() // 60 * 60 * 1000)),
                    "--port", str(load.PORT), "--records", "1000", "--schedules", "100",
                    "--epg-cache"]
            load.generate.generate(load.generate.parse_args(argv))
        else:
            root, _ = load.prepare(work, importer, "wal")
        os.environ["MIRAKC_EPG_DB_ARCH"] = config
        server = load.run.Server(argparse.Namespace(
            binary=binary, memory_limit=None, epg_fresh=True), root, load.PORT)
        server.wait_until(lambda: server.request("GET", "/api/version")[0] == 200, 120)
        time.sleep(15)
        services = [s["id"] for s in json.loads(server.request("GET", "/api/services")[1])]
        server.conn = None
        requests = multiprocessing.Process(
            target=load.shutdown_load, args=({"services": services},), daemon=True)
        requests.start()
        time.sleep(5)
        stopping = time.monotonic()
        os.killpg(server.pid, signal.SIGTERM)
        under_load = exited(server.process, 20)
        requests.kill()
        requests.join()
        stopped = time.monotonic()
        after = exited(server.process, 20)
        print(json.dumps({
            "config": config,
            "exited_under_load": under_load,
            "exited_after_load_stopped": after,
            "seconds_after_load_stopped": None if under_load else round(time.monotonic() - stopped, 2),
            "seconds_after_sigterm": round(time.monotonic() - stopping, 2),
            "returncode": server.process.returncode,
        }), flush=True)
        server.stop()
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    importer = str(Path(sys.argv[1]).resolve())
    for item in sys.argv[2:]:
        config, binary = item.split("=", 1)
        probe(config, str(Path(binary).resolve()), importer)
