#!/usr/bin/env python3
"""Measures the update of the recording schedules on EPG updates, mirakc #18 D4.

usage: measure_d4.py <bench dir of trial-sqlite> <mirakc> <label> <schedules> <out.jsonl> [jobs]

`update-schedules` is run every 20 s with the fixture's fake collector, which is switched to the
updated EIT and back after every job.  The time of each update is taken from the debug log
"Updated schedules", one for each service which has schedules.  Then the server is restarted
without the jobs for the idle PSS and the API latency.
"""
import json
import os
import random
import re
import shutil
import statistics
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import run  # noqa: E402

binary, label, schedules, out = sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]
jobs = int(sys.argv[6]) if len(sys.argv) > 6 else 5
os.environ["RUST_LOG"] = "info,mirakc_core::recording=debug"
workdir = Path(tempfile.mkdtemp())
args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"), "--schedules", schedules,
                       "--records", "100", "--port", "40987", "--base-time",
                       str(int(time.time() // 60) * 60000)])
root = workdir / "root"
expected = run.prepare(args, root)
config = json.loads((root / "config.yml").read_text())
config["jobs"]["update-schedules"]["schedule"] = "*/20 * * * * * *"
(root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
ansi = re.compile(r"\x1b\[[0-9;]*m")
values = {"label": label, "schedules": int(schedules)}
server = run.Server(args, root, args.port)


def lines():
    return [ansi.sub("", l) for l in server.log_path.read_text(errors="replace").splitlines()]


def saved(n):
    server.wait_until(
        lambda: sum("mirakc_core::epg" in l and "Saved schedules" in l for l in lines()) >= n, 200)
    time.sleep(2)


def updates():
    return [(int(m.group(1)), int(m.group(2))) for l in lines() if "Updated schedules" in l
            and (m := re.search(r"schedules\.len=(\d+) elapsed_us=(\d+)", l))]


try:
    run.wait_ready(server, expected, 60)
    saved(2)
    skip = len(updates())
    flag = root / "use-updated-eit"
    for n in range(jobs):
        flag.unlink() if flag.exists() else flag.touch()
        saved(3 + n)
    measured = updates()[skip:]
    elapsed = sorted(e for _, e in measured)
    values["updates"] = len(measured)
    values["schedules per update"] = statistics.median(n for n, _ in measured)
    values["update median us"] = statistics.median(elapsed)
    values["update p95 us"] = elapsed[int(len(elapsed) * 0.95)]
    values["update total ms per job"] = sum(elapsed) / jobs / 1000
    values["remaining schedules"] = len(json.loads(server.request("GET", "/api/recording/schedules")[1]))
    values["peak RSS MiB"] = run.process_stats(server.pid).get("peak_rss", 0) / 2**20
finally:
    server.stop()

os.environ["RUST_LOG"] = "info"
args.epg_fresh = True
config["jobs"] = {k: {**v, "disabled": True} for k, v in config["jobs"].items()}
server = run.Server(args, root, args.port)
try:
    run.wait_ready(server, expected, 60)
    time.sleep(3)
    values["idle PSS MiB"] = run.process_stats(server.pid)["pss"] / 2**20
    ids = [p["id"] for p in json.loads(server.request("GET", "/api/programs")[1])]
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
        values[f"{name} p99 ms"] = times[int(len(times) * 0.99)]
finally:
    server.stop()
shutil.rmtree(workdir, ignore_errors=True)
with open(out, "a") as f:
    f.write(json.dumps(values) + "\n")
