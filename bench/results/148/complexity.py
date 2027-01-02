#!/usr/bin/env python3
"""The size and complexity of the recording code before and after the resumption (#148).  Run in
the repository: complexity.py

The files and the functions are measured as in bench/results/117/complexity.py, which this uses.
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "117"))

import complexity as base  # noqa: E402

VERSIONS = [("current", "f36406b8"), ("resume", "5158c4e7")]
FILES = ["recording/mod.rs", "recording/content_source.rs", "recording/resume.rs"]


def measure(commit, name):
    shown = subprocess.run(["git", "show", f"{commit}:mirakc-core/src/{name}"],
                           capture_output=True, text=True)
    if shown.returncode:
        return None  # the file doesn't exist yet
    with tempfile.TemporaryDirectory() as tree:
        path = Path(tree) / "file.rs"
        path.write_text(base.production(shown.stdout))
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
        if result is None:
            continue
        print(json.dumps({"version": label, "file": name, **result}))
        for key, value in result.items():
            total[key] = total.get(key, 0) + value
    print(json.dumps({"version": label, "file": "total", **total}))
