#!/usr/bin/env python3
"""Measures the PSS of an idle server with and without the EPG.

usage: epg_memory.py <mirakc> <epg|noepg>
"""
import shutil, sys, tempfile, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "harness"))
import run
binary, drop = sys.argv[1], sys.argv[2] == "noepg"
workdir = Path(tempfile.mkdtemp())
args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"), "--schedules", "10",
                       "--records", "100", "--port", "40997", "--base-time", str(int(time.time() // 60) * 60000)])
root = workdir / "root"; expected = run.prepare(args, root)
if drop:
    for p in root.rglob("schedules.json"):
        if p.parent.name == "epg" or p.parent.name == "cache":
            p.unlink()
    for d in ["eit", "eit-updated"]:
        for p in (root / d).glob("*.jsonl"):
            p.write_text("")
server = run.Server(args, root, args.port)
try:
    if drop:
        server.wait_until(lambda: server.request("GET", "/api/version")[0] == 200, 60)
    else:
        run.wait_ready(server, expected, 60)
    time.sleep(10)
    v = run.process_stats(server.pid)
    n = run.count_of(server, "/api/programs")
    print("pss %.0f MiB programs %d" % (v["pss"] / 2**20, n))
finally:
    server.stop()
