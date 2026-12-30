#!/usr/bin/env python3
"""Compares D3 and a variant of the `programs` table (#120).

    measure.py <d3> <variant> [--name no-api] [--scenarios single,collect,memory,size]

One JSON object for each result is written to the standard output.  Linux only.
"""

import argparse
import hashlib
import json
import os
import random
import re
import shutil
import sqlite3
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

CONFIGS = [("d3", True), ("no-api", True)]  # The second name is set by `--name`.
COUNTS = {"program_by_id": (30, 200), "programs_by_service": (20, 10), "programs_all": (10, 2)}
# A collection gives the programs of 8 days.  The cache has those of yesterday too.
MIN_PROGRAMS = 15000


def emit(name, cache, scenario, round_no, **values):
    print(json.dumps({"config": name, "cache_dir": cache, "scenario": scenario,
                      "round": round_no, **values}), flush=True)


def prepare(work, binary, base_time, port, cache):
    root = work / str(port) / "fixture"
    argv = ["--out", str(root), "--base-time", str(base_time), "--port", str(port),
            "--records", "1000", "--schedules", "100", "--epg-cache"]
    expected = generate.generate(generate.parse_args(argv))["expected"]
    # Each variant makes its own database.  Otherwise, it would be rebuilt at every start.
    run.import_fixture(
        argparse.Namespace(binary=binary, port=port, timeout=120), root, expected)
    if not cache:
        config = json.loads((root / "config.yml").read_text())
        del config["epg"]["cache-dir"]
        (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    return root


def count_programs(server):
    status, body = server.request("GET", "/api/programs")
    return len(json.loads(body)) if status == 200 else 0


def start(binary, root, port, memory_limit=None):
    server_args = argparse.Namespace(binary=binary, memory_limit=memory_limit, epg_fresh=True)
    server = run.Server(server_args, root, port)
    server.wait_until(lambda: server.request("GET", "/api/version")[0] == 200, 60)
    server.wait_until(lambda: count_programs(server) >= MIN_PROGRAMS, 120)
    return server


def get_json(server, path):
    status, body = server.request("GET", path)
    assert status == 200, (path, status)
    return json.loads(body)


def read_log(server):
    return re.sub(r"\x1b\[[0-9;]*m", "", server.log_path.read_text(errors="replace"))


def collection_times(log):
    units = {"s": 1000, "ms": 1, "us": 0.001, "µs": 0.001, "ns": 0.000001, "m": 60000}
    return [round(sum(int(v) * units[u] for v, u in re.findall(
                r"([0-9]+)(ms|us|µs|ns|s|m)", line.split("elapsed=", 1)[1])), 1)
            for line in log.splitlines()
            if "Done" in line and 'job="update-schedules"' in line and "elapsed=" in line]


def single(args, fixtures, round_no):
    rng = random.Random(f"117:{round_no}")
    cpus = sorted(os.sched_getaffinity(0))
    server_cpus, client_cpus = set(cpus[len(cpus) // 2:]), set(cpus[: len(cpus) // 2])
    servers = {}
    try:
        for index, config in enumerate(CONFIGS):
            os.sched_setaffinity(0, server_cpus)
            servers[config] = start(args.binaries[config[0]], fixtures[config], args.port + index)
            os.sched_setaffinity(0, client_cpus)
        # The programs without cache_dir are those of a collection, which lack yesterday's.
        for cache in (True,):
            group = [c for c in CONFIGS if c[1] == cache]
            first = servers[group[0]]
            services = [s["id"] for s in get_json(first, "/api/services")]
            program_ids = [p["id"] for p in get_json(first, "/api/programs")]
            for config in group:
                programs = sorted(get_json(servers[config], "/api/programs"),
                                  key=lambda p: p["id"])
                emit(*config, "digest", round_no, programs=len(programs), sha256=hashlib.sha256(
                    json.dumps(programs, sort_keys=True).encode()).hexdigest()[:16])
            paths = {
                "program_by_id": lambda: f"/api/programs/{rng.choice(program_ids)}",
                "programs_by_service": lambda: f"/api/services/{rng.choice(services)}/programs",
                "programs_all": lambda: "/api/programs",
            }
            for scenario, (blocks, size) in COUNTS.items():
                samples = {config: api.Samples() for config in group}
                for block in range(-1, blocks):
                    requests = [paths[scenario]() for _ in range(size)]
                    for config in rng.sample(group, len(group)):
                        server = servers[config]
                        target = api.Samples() if block < 0 else samples[config]  # -1: warm up
                        target.block(server.pid, [
                            ((lambda p=path: server.request("GET", p)[0]), 200)
                            for path in requests])
                for config, sample in samples.items():
                    emit(*config, scenario, round_no, **sample.summary())
    finally:
        os.sched_setaffinity(0, set(cpus))
        for server in servers.values():
            server.stop()


def collect(args, fixtures, round_no):
    """Collections of changed and unchanged schedules, one server at a time."""
    for config in random.Random(f"117:u:{round_no}").sample(CONFIGS, len(CONFIGS)):
        name, cache = config
        root = fixtures[config]
        port = args.port + CONFIGS.index(config)
        config_path = root / "config.yml"
        original = config_path.read_text()
        settings = json.loads(original)
        settings["jobs"]["update-schedules"]["schedule"] = "*/4 * * * * * *"
        config_path.write_text(json.dumps(settings) + "\n")
        flag = root / "use-updated-eit"
        flag.unlink(missing_ok=True)
        saved = root / "cache.saved"
        shutil.copytree(root / "cache", saved)
        server = None
        try:
            server = start(args.binaries[name], root, port)
            rng = random.Random(f"117:u:{round_no}")
            program_ids = [p["id"] for p in get_json(server, "/api/programs")]
            latencies, not_ok = [], 0
            cpu = api.cpu_ns(server.pid)
            begin = time.monotonic()
            toggled = begin
            while time.monotonic() - begin < args.seconds * 2:
                if time.monotonic() - toggled >= 4:
                    toggled = time.monotonic()
                    flag.unlink() if flag.exists() else flag.touch()
                t0 = time.perf_counter()
                status, _ = server.request("GET", f"/api/programs/{rng.choice(program_ids)}")
                latencies.append((time.perf_counter() - t0) * 1e6)
                not_ok += status != 200
            cpu = (api.cpu_ns(server.pid) - cpu) / 1e6
            log = read_log(server)
            emit(name, cache, "collect", round_no, not_ok=not_ok,
                 collect_ms=collection_times(log), cpu_ms_with_requests=round(cpu),
                 log_errors=sum(" ERROR " in line for line in log.splitlines()),
                 count=len(latencies), p50_us=round(run.percentile(latencies, 50), 1),
                 p99_us=round(run.percentile(latencies, 99), 1),
                 max_us=round(max(latencies), 1))
        finally:
            if server:
                server.stop()
            config_path.write_text(original)
            flag.unlink(missing_ok=True)
            shutil.rmtree(root / "cache")
            saved.rename(root / "cache")


def measure_memory(args, fixtures, round_no):
    for config in random.Random(f"117:m:{round_no}").sample(CONFIGS, len(CONFIGS)):
        name, cache = config
        root = fixtures[config]
        port = args.port + CONFIGS.index(config)
        config_path = root / "config.yml"
        original = config_path.read_text()
        settings = json.loads(original)
        settings["jobs"]["update-schedules"]["schedule"] = "*/4 * * * * * *"
        config_path.write_text(json.dumps(settings) + "\n")
        flag = root / "use-updated-eit"
        flag.unlink(missing_ok=True)
        saved = root / "cache.saved"
        shutil.copytree(root / "cache", saved)
        result = {}
        server = None
        try:
            server = start(args.binaries[name], root, port, args.memory_limit)
            time.sleep(1)
            result["idle_pss_kib"] = api.memory_kib(server.pid)["Pss"]
            # Changed and unchanged schedules are collected.
            for _ in range(3):
                flag.unlink() if flag.exists() else flag.touch()
                time.sleep(4)
            time.sleep(2)
            result["collected_pss_kib"] = api.memory_kib(server.pid)["Pss"]
            memory.load(server, random.Random(f"117:m:{round_no}"))
            time.sleep(3)
            usage = api.memory_kib(server.pid)
            result["loaded_pss_kib"] = usage["Pss"]
            result["peak_rss_kib"] = usage["VmHWM"]
            result["collections"] = len(collection_times(read_log(server)))
        finally:
            if server:
                clean, cgroup = server.stop()
                result["clean_stop"] = clean
                if args.memory_limit:
                    result["cgroup"] = cgroup
            config_path.write_text(original)
            flag.unlink(missing_ok=True)
            shutil.rmtree(root / "cache")
            saved.rename(root / "cache")
        emit(name, cache, "memory_limited" if args.memory_limit else "memory", round_no, **result)


def size(args, fixtures, round_no):
    """The size of the database without free pages."""
    for config in CONFIGS:
        source = fixtures[config] / "cache" / "epg.sqlite3"
        with tempfile.TemporaryDirectory() as work:
            copy = Path(work) / "copy.sqlite3"
            conn = sqlite3.connect(source)
            conn.execute("VACUUM INTO ?", (str(copy),))
            programs = conn.execute("SELECT COUNT(*) FROM programs").fetchone()[0]
            tables = {}
            for table, column in (("segments", "data"), ("programs", "data")):
                tables[f"{table}_{column}_bytes"] = conn.execute(
                    f"SELECT SUM(LENGTH(CAST({column} AS BLOB))) FROM {table}").fetchone()[0]
            conn.close()
            emit(*config, "size", round_no, bytes=copy.stat().st_size, programs=programs, **tables)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("d3", type=Path)
    parser.add_argument("variant", type=Path)
    parser.add_argument("--name", default="no-api")
    parser.add_argument("--scenarios", default="single,collect,memory,size")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--seconds", type=float, default=12)
    parser.add_argument("--memory-limit", type=int)
    parser.add_argument("--port", type=int, default=41000)
    args = parser.parse_args()
    CONFIGS[1] = (args.name, True)
    args.binaries = {"d3": str(args.d3.resolve()), args.name: str(args.variant.resolve())}
    scenarios = {"single": single, "collect": collect, "memory": measure_memory, "size": size}
    base_time = run.current_minute()
    with tempfile.TemporaryDirectory(prefix="mirakc-117-") as work:
        fixtures = {
            config: prepare(Path(work), args.binaries[config[0]], base_time, args.port + index, config[1])
            for index, config in enumerate(CONFIGS)
        }
        for round_no in range(args.rounds):
            for name in args.scenarios.split(","):
                scenarios[name](args, fixtures, round_no)


if __name__ == "__main__":
    main()
