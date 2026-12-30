#!/usr/bin/env python3
"""Measures the memory and the startup time of the builds, one server at a time (#114).

    memory.py <baseline> <feature> <poc> [--rounds N] [--memory-limit BYTES]

The same requests are sent to each.  One JSON object for each run is written to the standard
output.  With --memory-limit, mirakc runs in a memory cgroup of that size.
"""

import argparse
import json
import os
import random
import tempfile
import time
from pathlib import Path

import api  # also sets up the import paths
import generate
import run


def private_dirty_kib(pid):
    for line in Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines():
        name, _, value = line.partition(":")
        if name == "Private_Dirty":
            return int(value.split()[0])


def load(server, rng):
    def get_json(path):
        status, body = server.request("GET", path)
        assert status == 200, (path, status)
        return json.loads(body)

    services = [s["id"] for s in get_json("/api/services")]
    programs = [p["id"] for p in get_json("/api/programs")]
    records = [r["id"] for r in get_json("/api/recording/records")]
    scheduled = {s["program"]["id"] for s in get_json("/api/recording/schedules")}
    soon = time.time() * 1000 + 6 * 3_600_000
    free = [p["id"] for p in get_json("/api/programs")
            if p["startAt"] > soon and p["id"] not in scheduled]
    for _ in range(2000):
        get_json(f"/api/programs/{rng.choice(programs)}")
        get_json(f"/api/recording/records/{rng.choice(records)}")
    for _ in range(100):
        get_json(f"/api/services/{rng.choice(services)}/programs")
    for _ in range(10):
        get_json("/api/programs")
        get_json("/api/recording/records")
    for program_id in rng.sample(free, 100):
        body = {"programId": program_id, "tags": ["bench"],
                "options": {"contentPath": f"bench/{program_id}.m2ts"}}
        assert server.request("POST", "/api/recording/schedules", body)[0] == 201
        assert server.request("DELETE", f"/api/recording/schedules/{program_id}")[0] == 200


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("feature", type=Path)
    parser.add_argument("poc", type=Path)
    parser.add_argument("--rounds", type=int, default=5)
    parser.add_argument("--memory-limit", type=int)
    parser.add_argument("--port", type=int, default=40950)
    args = parser.parse_args()
    configs = [("baseline", args.baseline, None), ("feature", args.feature, None),
               ("poc-8", args.poc, "8"), ("poc-16", args.poc, "16")]

    with tempfile.TemporaryDirectory(prefix="mirakc-114-") as work:
        root = Path(work) / "fixture"
        argv = ["--out", str(root), "--base-time", str(run.current_minute()),
                "--port", str(args.port), "--records", "1000", "--schedules", "100",
                "--epg-cache"]
        expected = generate.generate(generate.parse_args(argv))["expected"]
        run.import_fixture(
            argparse.Namespace(binary=str(args.baseline.resolve()), port=args.port, timeout=120),
            root, expected)
        for round_no in range(args.rounds):
            for name, binary, capacity in configs:
                os.environ.pop("MIRAKC_SQLITE_STMT_CACHE", None)
                if capacity is not None:
                    os.environ["MIRAKC_SQLITE_STMT_CACHE"] = capacity
                server_args = argparse.Namespace(
                    binary=str(binary.resolve()), memory_limit=args.memory_limit, epg_fresh=True)
                server = run.Server(server_args, root, args.port)
                result = {"config": name, "round": round_no}
                try:
                    _, data_ready = run.wait_ready(server, expected, 120)
                    result["data_ready_ms"] = round(data_ready, 1)
                    time.sleep(3)
                    result["idle_pss_kib"] = api.memory_kib(server.pid)["Pss"]
                    result["idle_private_dirty_kib"] = private_dirty_kib(server.pid)
                    load(server, random.Random(f"114:{round_no}"))
                    time.sleep(3)
                    memory = api.memory_kib(server.pid)
                    result["pss_kib"] = memory["Pss"]
                    result["private_dirty_kib"] = private_dirty_kib(server.pid)
                    result["peak_rss_kib"] = memory["VmHWM"]
                finally:
                    clean, cgroup = server.stop()
                    result["clean_stop"] = clean
                    if args.memory_limit:
                        result["cgroup"] = cgroup
                print(json.dumps(result), flush=True)


if __name__ == "__main__":
    main()
