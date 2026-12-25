#!/usr/bin/env python3
"""Measures the latency of the EPG APIs and the memory after using them (mirakc #75).

usage: measure_queries.py <bench dir of trial-sqlite> <mirakc> [rounds]

The server collects the fixture once, and is restarted without the jobs before the requests.
"""
import json
import os
import random
import statistics
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import run  # noqa: E402

binary = sys.argv[2]
rounds = int(sys.argv[3]) if len(sys.argv) > 3 else 3
results = {}
for r in range(rounds):
    workdir = Path(tempfile.mkdtemp())
    args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"), "--schedules", "10",
                           "--records", "100", "--port", "40987", "--base-time",
                           str(int(time.time() // 60) * 60000)])
    root = workdir / "root"
    expected = run.prepare(args, root)
    server = run.Server(args, root, args.port)
    try:
        run.wait_ready(server, expected, 60)
        server.wait_until(lambda: any("mirakc_core::epg" in l and "Saved schedules" in l
                                      for l in server.log_path.read_text(errors="replace").splitlines()), 90)
    finally:
        server.stop()
    args.epg_fresh = True
    server = run.Server(args, root, args.port)
    try:
        run.wait_ready(server, expected, 60)
        time.sleep(3)

        def add(name, value):
            results.setdefault(name, []).append(value)

        add("idle PSS before the requests MiB", run.process_stats(server.pid)["pss"] / 2**20)
        ids = [p["id"] for p in json.loads(server.request("GET", "/api/programs")[1])]
        services = [s["id"] for s in json.loads(server.request("GET", "/api/services")[1])]
        random.seed(r)
        for name, paths in [
            ("/api/programs/{id}", [f"/api/programs/{random.choice(ids)}" for _ in range(1000)]),
            ("/api/services/{id}/programs", [f"/api/services/{random.choice(services)}/programs" for _ in range(500)]),
            ("/api/programs", ["/api/programs"] * 100),
        ]:
            cpu = run.process_stats(server.pid)["cpu_ms"]
            times = []
            for path in paths:
                start = time.monotonic()
                status, _ = server.request("GET", path)
                times.append((time.monotonic() - start) * 1000)
                assert status == 200, (path, status)
            times.sort()
            add(f"{name} p50 ms", times[len(times) // 2])
            add(f"{name} p99 ms", times[int(len(times) * 0.99)])
            add(f"{name} CPU ms per request", (run.process_stats(server.pid)["cpu_ms"] - cpu) / len(paths))
        stats = run.process_stats(server.pid)
        add("idle PSS after the requests MiB", stats["pss"] / 2**20)
        add("peak RSS MiB", stats["peak_rss"] / 2**20)
    finally:
        server.stop()
for name, values in results.items():
    print(f"{name}: {statistics.median(values):.2f} [{min(values):.2f}-{max(values):.2f}]")
