#!/usr/bin/env python3
"""Measures the CPU time and the latency of the API for the statement cache (#114).

    api.py <baseline> <feature> <poc> [--rounds N] [--capacities 0,4,8,16,32]

<feature> has the `cache` feature of rusqlite without the calls of `prepare_cached()`.  The
capacities are given to <poc> by MIRAKC_SQLITE_STMT_CACHE.

One server runs for each configuration on its own copy of the same fixture, and short blocks of
requests are sent to them in turn in a random order, so that a drift of the machine affects all
of them alike.  One JSON object for each round, configuration and scenario is written to the
standard output.  Linux only.
"""

import argparse
import hashlib
import json
import os
import random
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")]

import generate  # noqa: E402
import run  # noqa: E402

# (number of blocks, requests in a block for each configuration)
COUNTS = {
    "program_by_id": (40, 250),
    "record_by_id": (40, 250),
    "programs_by_service": (30, 10),
    "programs_all": (10, 2),
    "records_list": (20, 3),
    "schedule_add_delete": (20, 20),
}


def cpu_ns(pid):
    # The CPU time of all the threads of the process (CPUCLOCK_SCHED).
    return time.clock_gettime_ns((~pid << 3) | 2)


def memory_kib(pid):
    result = {}
    for path, names in (("smaps_rollup", ("Pss", "Rss")), ("status", ("VmHWM",))):
        for line in Path(f"/proc/{pid}/{path}").read_text().splitlines():
            name, _, value = line.partition(":")
            if name in names:
                result[name] = int(value.split()[0])
    return result


class Samples:
    def __init__(self):
        self.cpu_ns = []  # per request, one for each block
        self.latencies = []  # µs
        self.count = 0

    def block(self, pid, requests):
        before = cpu_ns(pid)
        count = 0
        for request, expected_status in requests:
            t0 = time.perf_counter()
            status = request()
            self.latencies.append((time.perf_counter() - t0) * 1e6)
            assert status == expected_status, status
            count += 1
        self.cpu_ns.append((cpu_ns(pid) - before) / count)
        self.count += count

    def summary(self):
        values = {
            "count": self.count,
            "cpu_us": round(run.median(self.cpu_ns) / 1000, 2),
            "block_cpu_us": [round(v / 1000, 2) for v in self.cpu_ns],
            "max_us": round(max(self.latencies), 1),
        }
        for q in (50, 95, 99):
            values[f"p{q}_us"] = round(run.percentile(self.latencies, q), 1)
        return values


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("feature", type=Path)
    parser.add_argument("poc", type=Path)
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--capacities", default="0,4,8,16,32")
    parser.add_argument("--port", type=int, default=40960)
    args = parser.parse_args()

    configs = [("baseline", args.baseline, None), ("feature", args.feature, None)]
    configs += [(f"poc-{c}", args.poc, c) for c in args.capacities.split(",")]

    # The servers and the client run on different CPUs, so that they don't disturb each other.
    cpus = sorted(os.sched_getaffinity(0))
    server_cpus, client_cpus = set(cpus[len(cpus) // 2:]), set(cpus[: len(cpus) // 2])
    base_time = run.current_minute()

    with tempfile.TemporaryDirectory(prefix="mirakc-114-") as work:
        roots, expected = {}, None
        for index, (name, _, _) in enumerate(configs):
            roots[name] = Path(work) / name / "fixture"
            port = args.port + index
            argv = [
                "--out", str(roots[name]), "--base-time", str(base_time), "--port", str(port),
                "--records", "1000", "--schedules", "100", "--epg-cache",
            ]
            expected = generate.generate(generate.parse_args(argv))["expected"]
            run.import_fixture(
                argparse.Namespace(
                    binary=str(args.baseline.resolve()), port=port, timeout=120),
                roots[name], expected)

        digests = set()
        for round_no in range(args.rounds):
            rng = random.Random(f"114:{round_no}")
            servers, startup = {}, {}
            try:
                for index, (name, binary, capacity) in enumerate(configs):
                    os.environ.pop("MIRAKC_SQLITE_STMT_CACHE", None)
                    if capacity is not None:
                        os.environ["MIRAKC_SQLITE_STMT_CACHE"] = capacity
                    os.sched_setaffinity(0, server_cpus)
                    server_args = argparse.Namespace(
                        binary=str(binary.resolve()), memory_limit=None, epg_fresh=True)
                    servers[name] = run.Server(server_args, roots[name], args.port + index)
                    os.sched_setaffinity(0, client_cpus)
                    _, data_ready = run.wait_ready(servers[name], expected, 120)
                    time.sleep(2)
                    startup[name] = {
                        "data_ready_ms": round(data_ready, 1),
                        "idle_pss_kib": memory_kib(servers[name].pid)["Pss"],
                    }
                for name, values in startup.items():
                    print(json.dumps(
                        {"config": name, "round": round_no, "scenario": "startup", **values}))
                measure(servers, rng, round_no, digests)
                time.sleep(2)
                for name, server in servers.items():
                    memory = memory_kib(server.pid)
                    print(json.dumps({
                        "config": name, "round": round_no, "scenario": "memory",
                        "pss_kib": memory["Pss"], "rss_kib": memory["Rss"],
                        "peak_rss_kib": memory["VmHWM"]}), flush=True)
            finally:
                for server in servers.values():
                    server.stop()
        print(json.dumps({"response_digests": len(digests)}), flush=True)


def measure(servers, rng, round_no, digests):
    first = next(iter(servers.values()))

    def get_json(path):
        status, body = first.request("GET", path)
        assert status == 200, (path, status)
        return json.loads(body)

    services = [s["id"] for s in get_json("/api/services")]
    programs = get_json("/api/programs")
    program_ids = [p["id"] for p in programs]
    record_ids = [r["id"] for r in get_json("/api/recording/records")]
    scheduled = {s["program"]["id"] for s in get_json("/api/recording/schedules")}
    soon = time.time() * 1000 + 6 * 3_600_000
    free = [p["id"] for p in programs if p["startAt"] > soon and p["id"] not in scheduled]
    rng.shuffle(free)

    # The responses must be the same in all the configurations.
    fixed = [f"/api/programs/{program_ids[i]}" for i in range(0, len(program_ids), 97)]
    fixed += [f"/api/recording/records/{i}" for i in record_ids[::53]]
    fixed += [f"/api/services/{services[0]}/programs", "/api/programs", "/api/recording/records"]
    for server in servers.values():
        digest = hashlib.sha256()
        for path in fixed:
            status, body = server.request("GET", path)
            assert status == 200, (path, status)
            digest.update(body)
        digests.add(digest.hexdigest())

    paths = {
        "program_by_id": lambda: f"/api/programs/{rng.choice(program_ids)}",
        "record_by_id": lambda: f"/api/recording/records/{rng.choice(record_ids)}",
        "programs_by_service": lambda: f"/api/services/{rng.choice(services)}/programs",
        "programs_all": lambda: "/api/programs",
        "records_list": lambda: "/api/recording/records",
    }

    def get(server, path):
        return (lambda: server.request("GET", path)[0]), 200

    def add(server, program_id):
        body = {
            "programId": program_id,
            "options": {"contentPath": f"bench/{program_id}.m2ts"},
            "tags": ["bench"],
        }
        return (lambda: server.request("POST", "/api/recording/schedules", body)[0]), 201

    def delete(server, program_id):
        path = f"/api/recording/schedules/{program_id}"
        return (lambda: server.request("DELETE", path)[0]), 200

    order = list(servers)
    for scenario, (blocks, size) in COUNTS.items():
        if scenario == "schedule_add_delete":
            added = {name: Samples() for name in servers}
            deleted = {name: Samples() for name in servers}
            for block in range(blocks):
                # The same programs are added and removed in all the configurations.
                ids = free[block * size: (block + 1) * size]
                assert len(ids) == size
                for name in rng.sample(order, len(order)):
                    server = servers[name]
                    added[name].block(server.pid, [add(server, i) for i in ids])
                    deleted[name].block(server.pid, [delete(server, i) for i in ids])
            results = [("schedule_add", added), ("schedule_delete", deleted)]
        else:
            samples = {name: Samples() for name in servers}
            for block in range(-1, blocks):
                requests = [paths[scenario]() for _ in range(size)]
                for name in rng.sample(order, len(order)):
                    server = servers[name]
                    target = Samples() if block < 0 else samples[name]  # -1: warm up
                    target.block(server.pid, [get(server, path) for path in requests])
            results = [(scenario, samples)]
        for label, by_name in results:
            for name, sample in by_name.items():
                print(json.dumps({
                    "config": name, "round": round_no, "scenario": label, **sample.summary()}),
                    flush=True)


if __name__ == "__main__":
    main()
