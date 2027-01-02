#!/usr/bin/env python3
"""The size and complexity of the code of the connections of the EPG, with 4 connections and with
one (#145).  Run in the repository: complexity.py

The files and the functions are measured as in bench/results/117/complexity.py, which this uses.
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "117"))

import complexity as base  # noqa: E402

VERSIONS = [("four", "feat/issue-142-coverage"), ("one", "feat/issue-145-one")]
FILES = ["sqlite.rs", "sqlite/worker.rs", "epg/store.rs"]


def measure(commit, name):
    source = subprocess.run(["git", "show", f"{commit}:mirakc-core/src/{name}"], check=True,
                            capture_output=True, text=True).stdout
    with tempfile.TemporaryDirectory() as tree:
        path = Path(tree) / "file.rs"
        path.write_text(base.production(source))
        output = subprocess.run(["rust-code-analysis-cli", "-m", "-O", "json", "-p", str(path)],
                                check=True, capture_output=True, text=True).stdout
    unit = json.loads(output)
    metrics = unit["metrics"]
    functions = list(base.functions(unit))
    return {
        "sloc": metrics["loc"]["sloc"],
        "ploc": metrics["loc"]["ploc"],
        "functions": len(functions),
        "cognitive": sum(f["metrics"]["cognitive"]["sum"] for f in functions
                         if not any(c["kind"] == "function" for c in f["spaces"])),
        "branches": metrics["cyclomatic"]["sum"] - base.count_spaces(unit),
    }


for label, commit in VERSIONS:
    total = {}
    for name in FILES:
        result = measure(commit, name)
        print(json.dumps({"version": label, "file": name, **result}))
        for key, value in result.items():
            total[key] = total.get(key, 0) + value
    print(json.dumps({"version": label, "file": "total", **total}))
