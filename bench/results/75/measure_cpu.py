#!/usr/bin/env python3
"""Measures the CPU time of one collection of the EPG without any request (mirakc #75).

usage: measure_cpu.py <bench dir of trial-sqlite> <mirakc> [jobs]

TOGGLE=1 switches the collector to the updated EIT and back after every job.
"""
import json
import os
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import run  # noqa: E402

binary = sys.argv[2]
jobs = int(sys.argv[3]) if len(sys.argv) > 3 else 5
os.environ["RUST_LOG"] = "info"
workdir = Path(tempfile.mkdtemp())
args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"), "--schedules", "10",
                       "--records", "100", "--port", "40988", "--base-time", str(int(time.time() // 60) * 60000)])
root = workdir / "root"
expected = run.prepare(args, root)
config = json.loads((root / "config.yml").read_text())
config["jobs"]["update-schedules"]["schedule"] = "*/20 * * * * * *"
(root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
server = run.Server(args, root, args.port)


def saved(n):
    server.wait_until(
        lambda: sum("mirakc_core::epg" in l and "Saved schedules" in l
                    for l in server.log_path.read_text(errors="replace").splitlines()) >= n, 200)
    time.sleep(1)


try:
    run.wait_ready(server, expected, 60)
    # The startup job and the first scheduled one are not measured.
    saved(2)
    cpu = []
    last = run.process_stats(server.pid)["cpu_ms"]
    flag = root / "use-updated-eit"
    for n in range(jobs):
        if os.environ.get("TOGGLE"):
            flag.unlink() if flag.exists() else flag.touch()
        saved(3 + n)
        now = run.process_stats(server.pid)["cpu_ms"]
        cpu.append(now - last)
        last = now
finally:
    server.stop()
# The database with its WAL, or the files which replace it.
size = sum(p.stat().st_size for p in (root / "cache").rglob("*")
           if p.is_file() and (p.name.startswith("epg.sqlite3") or "epg-files" in p.parts))
print(f"CPU ms per job: {sorted(cpu)[len(cpu) // 2]:.0f} {sorted(cpu)}, stored EPG {size / 1e6:.1f} MB")
