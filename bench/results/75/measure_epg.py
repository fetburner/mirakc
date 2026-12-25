#!/usr/bin/env python3
"""Measures the peak memory, the duration and the API latency of saving the EPG (mirakc #75).

usage: measure_epg.py <bench dir of trial-sqlite> <mirakc> [saves] [memory limit]

TOGGLE=1 switches the collector to the updated EIT and back after every saving.  At the end the
server is restarted without the jobs, in order to measure the startup from the saved EPG.

`update-schedules` is run every 20 s with the fixture's fake collector.  RSS is sampled every
2 ms and GET /api/programs/{id} (answered by the EPG actor) is sent back to back.  The job is taken
from the log, and the written bytes from /proc/<pid>/io.
"""
import json
import os
import re
import shutil
import statistics
import sys
import tempfile
import threading
import time
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import run  # noqa: E402

binary = sys.argv[2]
saves = int(sys.argv[3]) if len(sys.argv) > 3 else 5
limit = sys.argv[4] if len(sys.argv) > 4 else None

workdir = Path(tempfile.mkdtemp())
argv = ["--binary", binary, "--label", "m", "--out", str(workdir / "out"), "--schedules", "10",
        "--records", "100", "--port", "40995", "--base-time", str(int(time.time() // 60) * 60000)]
argv += ["--size", os.environ.get("EPG_SIZE", "full")]
if limit:
    argv += ["--memory-limit", limit]
args = run.parse_args(argv)
root = workdir / "root"
expected = run.prepare(args, root)
config = json.loads((root / "config.yml").read_text())
config["jobs"]["update-schedules"]["schedule"] = "*/20 * * * * * *"
(root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
os.environ["RUST_LOG"] = "info,mirakc_core::file_util=debug"

server = run.Server(args, root, args.port)
samples, written, latencies, stop = [], [], [], threading.Event()


def sample():
    path = f"/proc/{server.pid}/status"
    while not stop.is_set():
        try:
            with open(path) as f:
                for line in f:
                    if line.startswith("VmRSS:"):
                        samples.append((time.time(), int(line.split()[1]) / 1024))
                        break
        except OSError:
            break
        try:
            with open(f"/proc/{server.pid}/io") as f:
                for line in f:
                    if line.startswith("write_bytes:"):
                        written.append((time.time(), int(line.split()[1])))
                        break
        except OSError:
            break
        time.sleep(0.002)


def probe(program_id):
    while not stop.is_set():
        start = time.time()
        status, _ = server.request("GET", f"/api/programs/{program_id}")
        latencies.append((start, time.time(), status))
        time.sleep(0.005)


try:
    run.wait_ready(server, expected, 60)
    programs = json.loads(server.request("GET", "/api/programs")[1])
    program_id = programs[len(programs) // 2]["id"]
    threads = [threading.Thread(target=sample), threading.Thread(target=probe, args=(program_id,))]
    for t in threads:
        t.start()
    deadline = time.time() + 30 * (saves + 2)
    log = server.log_path
    done = 0
    flag = root / "use-updated-eit"
    while time.time() < deadline:
        count = log.read_text(errors="replace").count("mirakc_core::epg: Saved schedules")
        if count >= saves + 1:
            break
        if os.environ.get("TOGGLE") and count > done:
            done = count
            flag.unlink() if flag.exists() else flag.touch()
        time.sleep(0.5)
    time.sleep(2)
    stats = run.process_stats(server.pid)
    stop.set()
    for t in threads:
        t.join()
finally:
    stop.set()
    clean, memory = server.stop()


def stamp(line):
    text = re.search(r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d+)(Z|[+-]\d\d:\d\d)", line)
    return datetime.fromisoformat(text.group(1) + text.group(2).replace("Z", "+00:00")).timestamp()


ansi = re.compile(r"\x1b\[[0-9;]*m")
lines = [ansi.sub("", l) for l in server.log_path.read_text(errors="replace").splitlines()]
# The span from the last "Collected programs" of a job to "Saved schedules" of the EPG: the
# serialization and the writing of the snapshot.
# From the start of a job of update-schedules to "Saved schedules" of the EPG.
windows = []
started = None
for line in lines:
    if "Performing..." in line and "update-schedules" in line:
        started = stamp(line)
    elif "mirakc_core::epg: Saved schedules" in line and started is not None:
        windows.append((started, stamp(line)))
        started = None
windows = windows[1:]  # the first one is the startup
segments = [int(m.group(1)) for line in lines if (m := re.search(r"Saved schedules segments.len=(\d+)", line))]

rows = []
for begin, end in windows:
    before = [v for t, v in samples if begin - 1.0 <= t < begin]
    during = [v for t, v in samples if begin <= t <= end + 0.05]
    waits = [(b - a) * 1000 for a, b, _ in latencies if a <= end and b >= begin]
    if not before or not during:
        continue
    start_bytes = [v for t, v in written if t < begin]
    end_bytes = [v for t, v in written if t <= end + 0.3]
    rows.append(((end - begin) * 1000, before[-1], max(during), max(during) - before[-1],
                 max(waits, default=0), (end_bytes[-1] - start_bytes[-1]) / 1e6))

quiet = sorted((b - a) * 1000 for a, b, _ in latencies
               if not any(a <= e + 0.5 and b >= s - 5 for s, e in windows))
print("jobs measured:", len(rows))
for name, i in (("job ms", 0), ("RSS before MiB", 1), ("RSS peak MiB", 2),
                ("RSS increase MiB", 3), ("API max latency during job ms", 4),
                ("written MB", 5)):
    values = [r[i] for r in rows]
    print(f"{name}: median {statistics.median(values):.1f} "
          f"[{min(values):.1f}-{max(values):.1f}]")
print("segments written per save:", segments[1:])
during = sorted((b - a) * 1000 for a, b, _ in latencies
                if any(a <= e + 0.5 and b >= s - 5 for s, e in windows))
print(f"API latency around collect and save: p95 {during[int(len(during) * 0.95)]:.2f} ms "
      f"p99 {during[int(len(during) * 0.99)]:.2f} ms")
print(f"API latency outside: p99 {quiet[int(len(quiet) * 0.99)]:.2f} ms max {quiet[-1]:.1f} ms")
print(f"peak RSS of the process {stats.get('peak_rss', 0) / 2**20:.1f} MiB, "
      f"cpu {stats.get('cpu_ms', 0):.0f} ms, non-200: {sum(s != 200 for *_, s in latencies)}, "
      f"cgroup {memory}")
for path in sorted((root / "cache").iterdir()):
    print("cache file", path.name, path.stat().st_size)
starts, pss, peaks = [], [], []
args.epg_fresh = True
for _ in range(5):
    server = run.Server(args, root, args.port)
    try:
        _, data_ready = run.wait_ready(server, expected, 60)
        time.sleep(3)
        stats = run.process_stats(server.pid)
        starts.append(data_ready)
        pss.append(stats["pss"] / 2**20)
        peaks.append(stats["peak_rss"] / 2**20)
    finally:
        server.stop()
print(f"restart: data_ready median {statistics.median(starts):.0f} ms, idle PSS median {statistics.median(pss):.1f} MiB, "
      f"peak RSS median {statistics.median(peaks):.1f} MiB")
shutil.copy(server.log_path, "/tmp/epgsave/last.log")
shutil.rmtree(workdir)
