"""Measures the idle memory and the list of schedules for some numbers of them: measure.py <mirakc>.

The same as `bench/results/86/measure.py` with the number of the schedules loaded into memory.

5 % of them are in the history.  The schedules are imported into SQLite as the harness does.
"""

import argparse
import json
import re
import shutil
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "harness"))
import run  # noqa: E402


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary")
    parser.add_argument("--schedules", type=int, nargs="+", default=[0, 100, 1000, 10000])
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--port", type=int, default=40986)
    options = parser.parse_args()

    for round_ in range(options.rounds):
        for n in options.schedules:
            work = Path(tempfile.mkdtemp())
            root = work / "root"
            args = run.parse_args(
                ["--binary", options.binary, "--label", "m", "--out", str(work / "out"),
                 "--storage", "sqlite", "--schedules", str(n), "--records", "0",
                 "--port", str(options.port), "--base-time", str(int(time.time() // 60) * 60000)])
            expected = run.prepare(args, root)
            server = run.Server(args, root, args.port)
            try:
                run.wait_ready(server, expected, args.timeout * 4)
                time.sleep(10)
                idle = run.process_stats(server.pid)
                latencies = []
                for _ in range(20):
                    start = time.monotonic()
                    status, body = server.request("GET", "/api/recording/schedules")
                    latencies.append((time.monotonic() - start) * 1000)
                    assert status == 200
                _, history = server.request("GET", "/api/recording/history")
                latencies.sort()
                log = re.sub(r"\x1b\[[0-9;]*m", "", server.log_path.read_text(errors="replace"))
                loaded = re.search(r"schedules\.len=(\d+)", log)
                print(json.dumps({
                    "loaded": int(loaded.group(1)) if loaded else None,
                    "schedules": len(json.loads(body)), "history": len(json.loads(history)),
                    "round": round_, "idle_pss_mib": round(idle["pss"] / 2**20, 2),
                    "list_p50_ms": round(latencies[10], 1), "list_bytes": len(body),
                    "peak_rss_mib": round(run.process_stats(server.pid)["peak_rss"] / 2**20, 2),
                }), flush=True)
            finally:
                server.stop()
                shutil.rmtree(work)


if __name__ == "__main__":
    main()
