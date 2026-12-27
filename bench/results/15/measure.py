"""Measures the memory and time of the list of records: measure.py <mirakc> [options].

The records are imported into SQLite as the harness does.  The peak of RSS is reset before the
requests, so that what only the list needs can be seen.
"""

import argparse
import hashlib
import json
import shutil
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "harness"))
import run  # noqa: E402


def memory(pid, key):
    for line in Path(f"/proc/{pid}/status").read_text().splitlines():
        if line.startswith(key + ":"):
            return int(line.split()[1]) / 1024
    raise KeyError(key)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary")
    parser.add_argument("--records", type=int, nargs="+", default=[100, 1000, 10000])
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--requests", type=int, default=20)
    parser.add_argument("--port", type=int, default=40987)
    parser.add_argument("--base-time", type=int, help="UNIX time in ms, the same to compare bodies")
    options = parser.parse_args()

    for n in options.records:
        work = Path(tempfile.mkdtemp())
        root = work / "root"
        args = run.parse_args(
            ["--binary", options.binary, "--label", "m", "--out", str(work / "out"),
             "--storage", "sqlite", "--schedules", "0", "--records", str(n),
             "--port", str(options.port),
             "--base-time", str(options.base_time or int(time.time() // 60) * 60000)])
        expected = run.prepare(args, root)
        try:
            for round_ in range(options.rounds):
                server = run.Server(args, root, args.port)
                try:
                    run.wait_ready(server, expected, args.timeout * 4)
                    time.sleep(10)
                    idle = run.process_stats(server.pid)
                    before = memory(server.pid, "VmRSS")
                    Path(f"/proc/{server.pid}/clear_refs").write_text("5")
                    latencies = []
                    for _ in range(options.requests):
                        start = time.monotonic()
                        status, body = server.request("GET", "/api/recording/records")
                        latencies.append((time.monotonic() - start) * 1000)
                        assert status == 200
                    peak = memory(server.pid, "VmHWM")
                    after = run.process_stats(server.pid)
                    latencies.sort()
                    items = json.loads(body)
                    canonical = json.dumps(items, sort_keys=True).encode()
                    print(json.dumps({
                        "records": len(items), "round": round_,
                        "idle_pss_mib": round(idle["pss"] / 2**20, 2),
                        "peak_increase_mib": round(peak - before, 2),
                        "after_pss_mib": round(after["pss"] / 2**20, 2),
                        "cpu_ms_per_request": round(
                            (after["cpu_ms"] - idle["cpu_ms"]) / options.requests, 1),
                        "p50_ms": round(latencies[len(latencies) // 2], 1),
                        "max_ms": round(latencies[-1], 1),
                        "bytes": len(body),
                        "body_sha256": hashlib.sha256(canonical).hexdigest()[:16],
                    }), flush=True)
                finally:
                    server.stop()
        finally:
            shutil.rmtree(work)


if __name__ == "__main__":
    main()
