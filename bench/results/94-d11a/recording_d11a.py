#!/usr/bin/env python3
"""bench/harness/recording.py with D3 as the importer of the fixture.

    IMPORTER=<d3> MIRAKC_EPG_DB_ARCH=<arch> recording_d11a.py <arguments of the harness>

D11a does not import schedules.json, so D3 makes the database of the EPG.
"""

import argparse
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")]

import run  # noqa: E402

original = run.import_fixture


def import_fixture(args, root, expected):
    importer = argparse.Namespace(**{**vars(args), "binary": os.environ["IMPORTER"]})
    original(importer, root, expected)


run.import_fixture = import_fixture

import recording as harness  # noqa: E402

harness.main()
