#!/usr/bin/env python3
"""bench/results/94/measure.py for D11a: 4, 2 and 1 connections (#94, #117).

    measure.py <mirakc> <importer> [--scenarios ...] [--memory-limit BYTES]

<mirakc> is built from D11a with the ways of #94.  <importer> is D3, which imports schedules.json
into the database of the EPG.  Linux only.
"""

import argparse
import hashlib
import http.client
import json
import os
import random
import re
import shutil
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [
    str(HERE.parents[1] / "harness"),
    str(HERE.parents[1] / "fixtures"),
    str(HERE.parent / "114"),
]

import api  # noqa: E402
import generate  # noqa: E402
import memory  # noqa: E402
import run  # noqa: E402

ARCHS = ["d3", "rw", "one"]  # 4, 2 and 1 connections
JOURNAL_MODES = ["wal"]
CONFIGS = [(arch, mode) for mode in JOURNAL_MODES for arch in ARCHS]
COUNTS = {"program_by_id": (30, 200), "programs_by_service": (20, 10), "programs_all": (10, 2)}


def prepare(work, binary, base_time, port, mode):  # binary: the importer
    """Makes a fixture whose database of the EPG uses the journal mode."""
    root = work / f"{port}" / "fixture"
    argv = ["--out", str(root), "--base-time", str(base_time), "--port", str(port),
            "--records", "1000", "--schedules", "100", "--epg-cache"]
    expected = generate.generate(generate.parse_args(argv))["expected"]
    config = json.loads((root / "config.yml").read_text())
    config["epg"]["sqlite"] = {"journal-mode": mode, "synchronous": "normal"}
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    os.environ["MIRAKC_EPG_DB_ARCH"] = "d3"
    run.import_fixture(
        argparse.Namespace(binary=binary, port=port, timeout=120), root, expected)
    return root, expected


def start(binary, root, port, arch, memory_limit=None):
    os.environ["MIRAKC_EPG_DB_ARCH"] = arch
    server_args = argparse.Namespace(binary=binary, memory_limit=memory_limit, epg_fresh=True)
    return run.Server(server_args, root, port)


def get_json(server, path):
    status, body = server.request("GET", path)
    assert status == 200, (path, status)
    return json.loads(body)


def threads(pid):
    return len(os.listdir(f"/proc/{pid}/task"))


def emit(arch, mode, scenario, round_no, **values):
    print(json.dumps({"arch": arch, "journal_mode": mode, "scenario": scenario,
                      "round": round_no, **values}), flush=True)


def percentiles(latencies):
    result = {"count": len(latencies), "max_us": round(max(latencies), 1)}
    for q in (50, 95, 99):
        result[f"p{q}_us"] = round(run.percentile(latencies, q), 1)
    return result


def single(args, fixtures, round_no):
    """CPU time and latency of one request at a time."""
    rng = random.Random(f"94:{round_no}")
    cpus = sorted(os.sched_getaffinity(0))
    server_cpus, client_cpus = set(cpus[len(cpus) // 2:]), set(cpus[: len(cpus) // 2])
    servers = {}
    try:
        for index, (arch, mode) in enumerate(CONFIGS):
            root, expected = fixtures[(arch, mode)]
            os.sched_setaffinity(0, server_cpus)
            server = start(args.binary, root, args.port + index, arch)
            os.sched_setaffinity(0, client_cpus)
            servers[(arch, mode)] = server
            run.wait_ready(server, expected, 120)
        first = servers[CONFIGS[0]]
        services = [s["id"] for s in get_json(first, "/api/services")]
        program_ids = [p["id"] for p in get_json(first, "/api/programs")]
        fixed = [f"/api/programs/{program_ids[i]}" for i in range(0, len(program_ids), 97)]
        fixed += [f"/api/services/{services[0]}/programs", "/api/programs"]
        for (arch, mode), server in servers.items():
            digest = hashlib.sha256()
            for path in fixed:
                status, body = server.request("GET", path)
                assert status == 200, (path, status)
                digest.update(body)
            emit(arch, mode, "digest", round_no, sha256=digest.hexdigest())
        paths = {
            "program_by_id": lambda: f"/api/programs/{rng.choice(program_ids)}",
            "programs_by_service": lambda: f"/api/services/{rng.choice(services)}/programs",
            "programs_all": lambda: "/api/programs",
        }
        for scenario, (blocks, size) in COUNTS.items():
            samples = {config: api.Samples() for config in CONFIGS}
            for block in range(-1, blocks):
                requests = [paths[scenario]() for _ in range(size)]
                for config in rng.sample(CONFIGS, len(CONFIGS)):
                    server = servers[config]
                    target = api.Samples() if block < 0 else samples[config]  # -1: warm up
                    target.block(server.pid, [
                        ((lambda p=path: server.request("GET", p)[0]), 200) for path in requests])
            for (arch, mode), sample in samples.items():
                emit(arch, mode, scenario, round_no, **sample.summary())
    finally:
        os.sched_setaffinity(0, set(cpus))
        for server in servers.values():
            server.stop()


class Loop(threading.Thread):
    """Gets all the programs over its own connection until stopped."""

    def __init__(self, port):
        super().__init__()
        self.port = port
        self.stop = threading.Event()
        self.latencies = []
        self.errors = 0

    def run(self):
        conn = http.client.HTTPConnection("127.0.0.1", self.port, timeout=60)
        while not self.stop.is_set():
            t0 = time.perf_counter()
            conn.request("GET", "/api/programs")
            response = conn.getresponse()
            response.read()
            if response.status != 200:
                self.errors += 1
            self.latencies.append((time.perf_counter() - t0) * 1e6)
        conn.close()


def timed_gets(server, rng, program_ids, seconds):
    latencies, errors = [], 0
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        t0 = time.perf_counter()
        status, _ = server.request("GET", f"/api/programs/{rng.choice(program_ids)}")
        latencies.append((time.perf_counter() - t0) * 1e6)
        if status != 200:
            errors += 1
    return latencies, errors


def concurrent(args, fixtures, round_no):
    """Latency of one program while all the programs are read repeatedly."""
    order = random.Random(f"94:c:{round_no}").sample(CONFIGS, len(CONFIGS))
    for arch, mode in order:
        root, expected = fixtures[(arch, mode)]
        port = args.port + CONFIGS.index((arch, mode))
        server = start(args.binary, root, port, arch)
        try:
            run.wait_ready(server, expected, 120)
            rng = random.Random(f"94:c:{round_no}")
            program_ids = [p["id"] for p in get_json(server, "/api/programs")]
            loop = Loop(port)
            loop.start()
            try:
                time.sleep(1)
                latencies, errors = timed_gets(server, rng, program_ids, args.seconds)
            finally:
                loop.stop.set()
                loop.join()
            emit(arch, mode, "by_id_during_all", round_no, errors=errors,
                 **percentiles(latencies))
            emit(arch, mode, "all_during_by_id", round_no, errors=loop.errors,
                 **percentiles(loop.latencies))
        finally:
            server.stop()


def parse_duration(text):
    """Milliseconds of a duration formatted by humantime."""
    units = {"s": 1000, "ms": 1, "us": 0.001, "µs": 0.001, "ns": 0.000001, "m": 60000}
    return sum(int(value) * units[unit]
               for value, unit in re.findall(r"([0-9]+)(ms|us|µs|ns|s|m)", text))


def collect(args, fixtures, round_no):
    """Latency of one program while changed schedules are collected and saved."""
    order = random.Random(f"94:u:{round_no}").sample(CONFIGS, len(CONFIGS))
    for arch, mode in order:
        root, expected = fixtures[(arch, mode)]
        port = args.port + CONFIGS.index((arch, mode))
        config_path = root / "config.yml"
        original = config_path.read_text()
        config = json.loads(original)
        config["jobs"]["update-schedules"]["schedule"] = "*/4 * * * * * *"
        config_path.write_text(json.dumps(config) + "\n")
        flag = root / "use-updated-eit"
        flag.unlink(missing_ok=True)
        # The updates change the database, so it is put back for the other scenarios.
        saved = root / "cache.saved"
        shutil.copytree(root / "cache", saved)
        server = start(args.binary, root, port, arch)
        stop = threading.Event()

        def toggle():
            while not stop.wait(4):
                if flag.exists():
                    flag.unlink()
                else:
                    flag.touch()

        toggler = threading.Thread(target=toggle)
        try:
            run.wait_ready(server, expected, 120)
            rng = random.Random(f"94:u:{round_no}")
            program_ids = [p["id"] for p in get_json(server, "/api/programs")]
            toggler.start()
            latencies, errors = timed_gets(server, rng, program_ids, args.seconds * 2)
            # Before the server stops, which logs errors of its own.
            log = re.sub(r"\x1b\[[0-9;]*m", "", server.log_path.read_text(errors="replace"))
        finally:
            stop.set()
            if toggler.is_alive():
                toggler.join()
            server.stop()
            config_path.write_text(original)
            flag.unlink(missing_ok=True)
            shutil.rmtree(root / "cache")
            saved.rename(root / "cache")
        jobs = [parse_duration(line.split("elapsed=", 1)[1])
                for line in log.splitlines()
                if "Done" in line and 'job="update-schedules"' in line and "elapsed=" in line]
        # 404 is expected: a program may be removed by the update.
        emit(arch, mode, "by_id_during_collect", round_no, not_ok=errors,
             collect_ms=[round(v, 1) for v in jobs],
             log_errors=sum(1 for line in log.splitlines() if " ERROR " in line),
             busy=log.count("database is locked"),
             error_samples=[line[:400] for line in log.splitlines() if " ERROR " in line][:3],
             **percentiles(latencies))


def measure_memory(args, fixtures, round_no):
    order = random.Random(f"94:m:{round_no}").sample(CONFIGS, len(CONFIGS))
    for arch, mode in order:
        root, expected = fixtures[(arch, mode)]
        port = args.port + CONFIGS.index((arch, mode))
        server = start(args.binary, root, port, arch, args.memory_limit)
        result = {}
        try:
            _, data_ready = run.wait_ready(server, expected, 120)
            result["data_ready_ms"] = round(data_ready, 1)
            time.sleep(3)
            result["idle_pss_kib"] = api.memory_kib(server.pid)["Pss"]
            result["idle_private_dirty_kib"] = memory.private_dirty_kib(server.pid)
            result["idle_threads"] = threads(server.pid)
            rng = random.Random(f"94:m:{round_no}")
            memory.load(server, rng)
            program_ids = [p["id"] for p in get_json(server, "/api/programs")]
            loop = Loop(port)
            loop.start()
            try:
                timed_gets(server, rng, program_ids, args.seconds / 2)
            finally:
                loop.stop.set()
                loop.join()
            time.sleep(3)
            usage = api.memory_kib(server.pid)
            result["pss_kib"] = usage["Pss"]
            result["private_dirty_kib"] = memory.private_dirty_kib(server.pid)
            result["peak_rss_kib"] = usage["VmHWM"]
            result["threads"] = threads(server.pid)
        finally:
            clean, cgroup = server.stop()
            result["clean_stop"] = clean
            if args.memory_limit:
                result["cgroup"] = cgroup
        scenario = "memory_limited" if args.memory_limit else "memory"
        emit(arch, mode, scenario, round_no, **result)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("importer", type=Path)
    parser.add_argument("--scenarios", default="single,concurrent,collect,memory")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--seconds", type=float, default=20)
    parser.add_argument("--memory-limit", type=int)
    parser.add_argument("--port", type=int, default=40970)
    args = parser.parse_args()
    args.binary = str(args.binary.resolve())
    args.importer = str(args.importer.resolve())
    scenarios = {"single": single, "concurrent": concurrent, "collect": collect,
                 "memory": measure_memory}
    base_time = run.current_minute()
    with tempfile.TemporaryDirectory(prefix="mirakc-94-") as work:
        fixtures = {
            (arch, mode): prepare(Path(work), args.importer, base_time, args.port + index, mode)
            for index, (arch, mode) in enumerate(CONFIGS)
        }
        for round_no in range(args.rounds):
            for name in args.scenarios.split(","):
                scenarios[name](args, fixtures, round_no)


if __name__ == "__main__":
    main()
