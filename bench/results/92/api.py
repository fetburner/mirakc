#!/usr/bin/env python3
"""Compares /api/programs of two binaries, after the import and after a collection of updates.

    api.py <baseline> <poc>

A JSON object is written to the standard output.
"""

import argparse
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")]

import generate  # noqa: E402
import run  # noqa: E402


def programs(server):
    items = json.loads(server.request("GET", "/api/programs")[1])
    for item in items:
        # Their order was that of a `HashMap`.
        item.get("audios", []).sort(key=lambda audio: audio["componentType"])
    return items


def start(binary, root, port, expected, collect):
    args = argparse.Namespace(binary=str(binary), memory_limit=None, epg_fresh=not collect)
    server = run.Server(args, root, port)
    try:
        run.wait_ready(server, expected, 120)
        if collect:
            server.wait_until(
                lambda: b'job="update-schedules" elapsed'
                in server.log_path.read_bytes().replace(b"\x1b[3m", b"").replace(b"\x1b[0m", b"")
                .replace(b"\x1b[2m", b""),
                300,
            )
        return programs(server)
    finally:
        server.stop()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("poc", type=Path)
    parser.add_argument("--port", type=int, default=40996)
    args = parser.parse_args()

    work = Path(tempfile.mkdtemp(prefix="mirakc-92-"))
    base_time = run.current_minute()
    imported, collected = {}, {}
    for name, binary in (("baseline", args.baseline), ("poc", args.poc)):
        root = work / name / "fixture"
        argv = [
            "--out", str(root), "--base-time", str(base_time), "--port", str(args.port),
            "--records", "10", "--schedules", "10", "--epg-cache",
        ]
        expected = generate.generate(generate.parse_args(argv))["expected"]
        imported[name] = start(binary.resolve(), root, args.port, expected, False)
        (root / "use-updated-eit").touch()
        collected[name] = start(binary.resolve(), root, args.port, expected, True)

    changed = sum(
        1
        for before, after in zip(imported["baseline"], collected["baseline"])
        if before != after
    )
    print(json.dumps({
        "programs": [len(imported["poc"]), len(collected["poc"])],
        "changed_by_the_collection": changed,
        "same_after_import": imported["baseline"] == imported["poc"],
        "same_after_collection": collected["baseline"] == collected["poc"],
    }))
    shutil.rmtree(work)


if __name__ == "__main__":
    main()
