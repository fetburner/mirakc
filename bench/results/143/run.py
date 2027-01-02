#!/usr/bin/env python3
"""bench/harness/recording.py with the programs API added to the load, and memory samples (#143).

    SAMPLES=<file> [IMPORTER=<d3>] run.py <arguments of the harness>

IMPORTER makes the database of the EPG for D11a, which does not import schedules.json.
One JSON object for each server which has run is appended to SAMPLES.  Linux, cgroup v1 only.
"""

import argparse
import json
import os
import random
import re
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")]

import run  # noqa: E402

UNITS = {"h": 3600e3, "m": 60e3, "s": 1e3, "ms": 1, "us": 1e-3, "ns": 1e-6}


def memory_stat(path):
    return {k: int(v) for k, v in
            (line.split() for line in (path / "memory.stat").read_text().splitlines())}


def smaps(pid):
    values = {}
    for line in (run.read_text(f"/proc/{pid}/smaps_rollup") or "").splitlines():
        key, _, rest = line.partition(":")
        if key in ("Pss", "Anonymous"):
            values[key] = int(rest.split()[0]) * 1024
    return values


class Server(run.Server):
    def __init__(self, args, root, port, trace_log=None):
        super().__init__(args, root, port, trace_log)
        self.binary = args.binary
        self.peaks = {}
        self.last = {}
        self.stopped = threading.Event()
        self.sampler = threading.Thread(target=self.sample_loop, daemon=True)
        self.sampler.start()

    def peak(self, key, value):
        self.peaks[key] = max(self.peaks.get(key, 0), value)

    def sample(self):
        path = self.cgroup.path
        stat = memory_stat(path)
        self.peak("anon", stat["total_rss"])
        self.peak("file", stat["total_cache"])
        self.peak("shmem", stat.get("total_shmem", 0))
        self.last["major_faults"] = stat["total_pgmajfault"]
        mirakc = smaps(self.pid)
        if mirakc:
            self.peak("mirakc_pss", mirakc["Pss"])
            self.peak("mirakc_anon", mirakc["Anonymous"])
            self.last["mirakc_pss"] = mirakc["Pss"]
            self.last.update(run.process_stats(self.pid))
        children = sum(smaps(pid).get("Pss", 0)
                       for pid in (path / "cgroup.procs").read_text().split()
                       if int(pid) != self.pid)
        self.peak("children_pss", children)

    def sample_loop(self):
        while not self.stopped.wait(0.5):
            try:
                if self.process.poll() is None:
                    self.sample()
            except (OSError, ValueError, KeyError) as err:
                self.last["sample_error"] = repr(err)

    def stop(self):
        alive = self.process.poll() is None
        self.stopped.set()
        self.sampler.join()
        path = self.cgroup.path
        if path:
            self.last["failcnt"] = int((path / "memory.failcnt").read_text())
            self.last["max_usage"] = int((path / "memory.max_usage_in_bytes").read_text())
        uptime = time.monotonic() - self.started
        clean, memory = super().stop()
        log = re.sub(r"\x1b\[[0-9;]*m", "", self.log_path.read_text(errors="replace"))
        collections = [
            sum(float(n) * UNITS[u] for n, u in re.findall(r"(\d+)(ms|us|ns|h|m|s)", m))
            for m in re.findall(r'Done job="update-schedules" elapsed=([^\n]*)', log)
        ]
        result = {
            "binary": self.binary,
            "arch": os.environ.get("MIRAKC_EPG_DB_ARCH"),
            "uptime_s": uptime,
            "alive_at_stop": alive,
            "clean": clean,
            "oom_kills": memory.get("oom_kills"),
            "cgroup_error": self.cgroup.error,
            "peaks": self.peaks,
            "last": self.last,
            "collections": len(collections),
            "collection_ms_max": max(collections, default=None),
            "collections_skipped": log.count("Already running, skip"),
            "errors": len(re.findall(r" ERROR ", log)),
            "error_samples": re.findall(r" ERROR ([^\n]{0,200})", log)[:5],
            "locked": log.count("database is locked"),
            "panics": log.count("panicked"),
            "removed_from_epg": log.count("Removed from EPG"),
        }
        with open(os.environ["SAMPLES"], "a") as f:
            f.write(json.dumps(result) + "\n")
        return clean, memory


run.Server = Server

if os.environ.get("IMPORTER"):
    original = run.import_fixture

    def import_fixture(args, root, expected):
        importer = argparse.Namespace(**{**vars(args), "binary": os.environ["IMPORTER"]})
        original(importer, root, expected)

    run.import_fixture = import_fixture

import recording as harness  # noqa: E402


def timed(load, client, name, path, trial, allowed=()):
    started = time.perf_counter()
    status, body = client.request("GET", path)
    latency = (time.perf_counter() - started) * 1000
    if status == 200:
        load.add(f"{name} ({load.phase})", "latency", latency, "ms", trial)
        return body
    if status not in allowed:
        load.errors.append(f"GET {path}: {status}")


def programs_all(self):
    client = harness.Client(self.args.port)
    trial = 0
    while not self.stop.wait(1.0):
        timed(self, client, "programs_all", "/api/programs", trial)
        trial += 1


def program_by_id(self):
    client = harness.Client(self.args.port)
    rng = random.Random(f"{self.args.seed}:program")
    ids = [p["id"] for p in client.get_json("/api/programs")]
    trial = 0
    while not self.stop.wait(self.args.api_interval):
        # An EPG update may have removed the program.
        timed(self, client, "program_by_id", f"/api/programs/{rng.choice(ids)}", trial, (404,))
        trial += 1


api = harness.Load.api


def all_api(self):
    self.start(self.programs_all)
    self.start(self.program_by_id)
    api(self)


harness.Load.programs_all = programs_all
harness.Load.program_by_id = program_by_id
harness.Load.api = all_api

harness.main()
