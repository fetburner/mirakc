#!/usr/bin/env python3
"""Compares the API responses and the startup time of two binaries on the same fixture.

    measure.py <baseline> <poc> [--trials N] [--records N] [--schedules N]

A JSON object is written to the standard output.
"""

import argparse
import json
import shutil
import sqlite3
import statistics
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")]

import generate  # noqa: E402
import run  # noqa: E402

PATHS = ["/api/services", "/api/channels", "/api/programs"]


def server_args(binary):
    return argparse.Namespace(binary=str(binary), memory_limit=None, epg_fresh=True)


def start(binary, root, expected, port):
    server = run.Server(server_args(binary), root, port)
    try:
        http_ready, data_ready = run.wait_ready(server, expected, 120)
        responses = {path: server.request("GET", path)[1] for path in PATHS}
    finally:
        server.stop()
    return http_ready, data_ready, responses


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("poc", type=Path)
    parser.add_argument("--trials", type=int, default=5)
    parser.add_argument("--records", type=int, default=1000)
    parser.add_argument("--schedules", type=int, default=100)
    parser.add_argument("--port", type=int, default=40993)
    args = parser.parse_args()

    work = Path(tempfile.mkdtemp(prefix="mirakc-93-"))
    binaries = {"baseline": args.baseline.resolve(), "poc": args.poc.resolve()}
    base_time = run.current_minute()
    result = {"trials": args.trials, "first_start_ms": {}, "http_ready_ms": {}, "data_ready_ms": {}}
    roots, expected, first = {}, {}, {}
    for name, binary in binaries.items():
        roots[name] = work / name / "fixture"
        argv = [
            "--out", str(roots[name]), "--base-time", str(base_time), "--port", str(args.port),
            "--records", str(args.records), "--schedules", str(args.schedules), "--epg-cache",
        ]
        expected[name] = generate.generate(generate.parse_args(argv))["expected"]
        # Imports the JSON files into the database.
        _, data_ready, first[name] = start(binary, roots[name], expected[name], args.port)
        result["first_start_ms"][name] = data_ready
        result["http_ready_ms"][name] = []
        result["data_ready_ms"][name] = []

    later = {}
    for _ in range(args.trials):
        for name, binary in binaries.items():
            http_ready, data_ready, later[name] = start(
                binary, roots[name], expected[name], args.port
            )
            result["http_ready_ms"][name].append(http_ready)
            result["data_ready_ms"][name].append(data_ready)

    cache = roots["poc"] / "cache"
    result["bytes"] = {
        name: (roots["baseline"] / "cache" / name).stat().st_size
        for name in ("services.json", "clocks.json")
    }
    with sqlite3.connect(cache / "epg.sqlite3") as db:
        result["rows"] = {
            table: db.execute(f"SELECT count(*) FROM {table}").fetchone()[0]
            for table in ("services", "clocks", "segments", "programs")
        }
        result["foreign_key_violations"] = len(db.execute("PRAGMA foreign_key_check").fetchall())
    (cache / "services.json").unlink()
    (cache / "clocks.json").unlink()
    _, _, without_json = start(binaries["poc"], roots["poc"], expected["poc"], args.port)

    result["same_responses"] = {
        path: len(
            {r[path] for r in (first["baseline"], first["poc"], later["baseline"], later["poc"], without_json)}
        )
        == 1
        for path in PATHS
    }
    result["response_bytes"] = {path: len(later["poc"][path]) for path in PATHS}
    for key in ("http_ready_ms", "data_ready_ms"):
        result[f"median_{key}"] = {n: statistics.median(v) for n, v in result[key].items()}
    print(json.dumps(result))
    shutil.rmtree(work)


if __name__ == "__main__":
    main()
