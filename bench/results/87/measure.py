"""Measures the idle memory and the recording history for some numbers of entries.

measure.py <mirakc> <label> [--history N ...]

The number of active schedules is fixed.  The history entries have the extended program
information, unlike those of `bench/fixtures/generate.py`.
"""

import argparse
import json
import shutil
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "harness"))
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "fixtures"))
import generate  # noqa: E402
import run  # noqa: E402

ACTIVE = 100


def patch_schedules(num_history):
    original = generate.make_schedules

    def make_schedules(rng, root, channels, services, collected, base_ms, count):
        original(rng, root, channels, services, collected, base_ms, 0)
        with_extended = [c for c in collected if c[2] is not None]
        path = root / "recording" / "schedules.v1.json"
        schedules = []
        future = [c for c in collected if c[1]["startTime"] >= base_ms + 2 * generate.HOUR_MS]
        for service, event, extended in rng.sample(future, ACTIVE):
            pid = generate.program_id(service, event["eventId"])
            schedules.append({
                "state": "scheduled",
                "program": generate.epg_program(service, event, extended),
                "service": generate.epg_service(channels, service),
                "options": generate.options(rng, f"scheduled/{pid}.m2ts"),
                "tags": generate.tags(rng),
            })
        for n in range(num_history):
            service, event, extended = rng.choice(with_extended)
            event = dict(event, eventId=30000 + n,
                         startTime=base_ms - rng.randrange(1, 48) * generate.HOUR_MS)
            pid = generate.program_id(service, event["eventId"])
            schedules.append({
                "state": "finished",
                "program": generate.epg_program(service, event, extended),
                "service": generate.epg_service(channels, service),
                "options": generate.options(rng, f"history/{pid}.m2ts"),
                "tags": generate.tags(rng),
            })
        generate.write(path, generate.dumps(schedules))
        return {"active": ACTIVE, "history": num_history, "states": {}}

    generate.make_schedules = make_schedules
    return original


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary")
    parser.add_argument("label")
    parser.add_argument("--history", type=int, nargs="+", default=[0, 30, 300, 3000])
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--port", type=int, default=40987)
    options = parser.parse_args()

    for round_ in range(options.rounds):
        for n in options.history:
            work = Path(tempfile.mkdtemp())
            root = work / "root"
            args = run.parse_args(
                ["--binary", options.binary, "--label", "m", "--out", str(work / "out"),
                 "--storage", "sqlite", "--schedules", str(ACTIVE), "--records", "0",
                 "--port", str(options.port), "--base-time", str(int(time.time() // 60) * 60000)])
            original = patch_schedules(n)
            try:
                expected = run.prepare(args, root)
            finally:
                generate.make_schedules = original
            server = run.Server(args, root, args.port)
            try:
                run.wait_ready(server, expected, args.timeout * 4)
                time.sleep(10)
                idle = run.process_stats(server.pid)
                latencies = []
                for _ in range(30):
                    start = time.monotonic()
                    status, body = server.request("GET", "/api/recording/history")
                    latencies.append((time.monotonic() - start) * 1000)
                    assert status == 200
                after = run.process_stats(server.pid)
                latencies.sort()
                print(json.dumps({
                    "label": options.label, "round": round_,
                    "history": len(json.loads(body)), "body_bytes": len(body),
                    "idle_pss_mib": round(idle["pss"] / 2**20, 2),
                    "list_p50_ms": round(latencies[15], 2),
                    "list_max_ms": round(latencies[-1], 2),
                    "list_cpu_ms": round((after["cpu_ms"] - idle["cpu_ms"]) / 30, 2),
                    "peak_rss_mib": round(after["peak_rss"] / 2**20, 2),
                }), flush=True)
            finally:
                server.stop()
                shutil.rmtree(work)


if __name__ == "__main__":
    main()
