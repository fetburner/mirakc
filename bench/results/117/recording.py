#!/usr/bin/env python3
"""Runs `bench/harness/recording.py` on a database which is made by D3 (#117).

    D3=<d3> recording.py <the arguments of bench/harness/recording.py>

D11a doesn't import schedules.json, so it cannot prepare the fixture by itself.
"""

import argparse
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "harness"))
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "fixtures"))

import run  # noqa: E402

import_fixture = run.import_fixture


def import_by_d3(args, root, expected):
    import_fixture(argparse.Namespace(
        binary=os.environ["D3"], port=args.port, timeout=args.timeout), root, expected)


run.import_fixture = import_by_d3

# This file has the same name as the harness, which is loaded by its path.
import importlib.util  # noqa: E402

spec = importlib.util.spec_from_file_location(
    "harness_recording", Path(__file__).resolve().parents[2] / "harness" / "recording.py")
harness = importlib.util.module_from_spec(spec)
spec.loader.exec_module(harness)
harness.main()
