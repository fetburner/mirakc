#!/usr/bin/env python3
"""Measures the settings of the database of the EPG, mirakc #18 D7.

usage: measure_d7.py <bench dir of trial-sqlite> <mirakc> <out.jsonl>

EPG_SQLITE="cache-size=<bytes>,mmap-size=<bytes>" sets the database of the EPG (the bench dir has
to support it).  The EPG is collected once, and the server is restarted without the jobs before
the measurements.  COLD=1 drops the page cache before the restart.  LIMIT=<bytes> puts the
server in a cgroup with the memory limit.
"""
import json
import os
import random
import re
import shutil
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import run  # noqa: E402

binary, out = sys.argv[2], sys.argv[3]
os.environ["RUST_LOG"] = "info"
workdir = Path(tempfile.mkdtemp())
args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"), "--schedules", "10",
                       "--records", "100", "--port", "40986", "--base-time",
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
if os.environ.get("LIMIT"):
    args.memory_limit = int(os.environ["LIMIT"])
cold = bool(os.environ.get("COLD"))
if cold:
    os.sync()
    Path("/proc/sys/vm/drop_caches").write_text("3")

values = {"settings": os.environ.get("EPG_SQLITE", ""), "cold": cold, "limit": os.environ.get("LIMIT", "")}


def counters(prefix, server):
    stats = run.process_stats(server.pid)
    cgroup = server.cgroup.read()
    fields = run.read_text(f"/proc/{server.pid}/stat").rsplit(")", 1)[1].split()
    values[f"{prefix} PSS MiB"] = stats["pss"] / 2**20
    values[f"{prefix} cgroup current MiB"] = cgroup.get("cgroup_current", 0) / 2**20
    values[f"{prefix} cgroup peak MiB"] = cgroup.get("cgroup_peak", 0) / 2**20
    values[f"{prefix} major faults"] = int(fields[9])
    values[f"{prefix} oom kills"] = cgroup.get("oom_kills", 0)
    for line in (run.read_text(f"/proc/{server.pid}/io") or "").splitlines():
        if line.startswith("read_bytes:"):
            values[f"{prefix} read MB"] = int(line.split()[1]) / 1e6


server = run.Server(args, root, args.port)
try:
    start = time.monotonic()
    server.wait_until(lambda: server.request("GET", "/api/version")[0] == 200, 60)
    values["api ready ms"] = (time.monotonic() - start) * 1000
    begin = time.monotonic()
    status, body = server.request("GET", "/api/programs")
    values["first /api/programs ms"] = (time.monotonic() - begin) * 1000
    ids = [p["id"] for p in json.loads(body)]
    assert status == 200 and len(ids) >= expected["programs"]
    time.sleep(2)
    counters("idle", server)
    services = [s["id"] for s in json.loads(server.request("GET", "/api/services")[1])]
    random.seed(1)
    for name, paths in [
        ("programs/{id}", [f"/api/programs/{random.choice(ids)}" for _ in range(1000)]),
        ("services/{id}/programs", [f"/api/services/{random.choice(services)}/programs" for _ in range(500)]),
        ("programs", ["/api/programs"] * 100),
    ]:
        times = []
        for path in paths:
            begin = time.monotonic()
            status, _ = server.request("GET", path)
            times.append((time.monotonic() - begin) * 1000)
            assert status == 200, (path, status)
        times.sort()
        for label, q in [("p50", 0.5), ("p95", 0.95), ("p99", 0.99)]:
            values[f"{name} {label} ms"] = times[int(len(times) * q)]
    counters("after", server)
    log = server.log_path.read_text(errors="replace")
    opened = [l for l in log.splitlines() if "Opened a database" in l and "epg.sqlite3" in l]
    values["pragmas"] = re.findall(r"cache_size: -?\d+, mmap_size: -?\d+", opened[0]) if opened else []
finally:
    server.stop()
shutil.rmtree(workdir, ignore_errors=True)
with open(out, "a") as f:
    f.write(json.dumps(values) + "\n")
