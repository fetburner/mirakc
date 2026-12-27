#!/usr/bin/env python3
"""Compares the complexity of `mirakc-core` between versions: measure.py > result.json

Needs `rust-code-analysis-cli` 0.0.25 and the commits below.  Only the production code is measured:
test files and `#[cfg(test)]` modules are removed.
"""

import collections
import json
import os
import re
import subprocess
import tempfile
from pathlib import Path

# (name, commit, patch of `bench/results/` to apply)
VERSIONS = [
    ("json", "ee90a71c", None),        # before SQLite (A')
    ("sqlite", "e654a2c0", None),      # trial-sqlite (B)
    ("h1", "61ed1dbb", None),          # #87
    ("queue-base", "1c828535", None),
    ("queue", "1c828535", "89/poc.patch"),  # #89
    ("schedules", "dbc029db", None),   # #86
    ("epg-json", "c721aa3b", None),    # D3 with JSON files (D3J)
    ("epg-sqlite", "86c9062b", None),  # D3
]

# The calls which keep the memory and the storage consistent.  Forgetting one of them is a bug.
SYNC_CALLS = [
    "save_schedules", "save", "commit", "commit_or_retry", "fetch", "evict_schedules",
    "rebuild_queue", "set_timer", "update_timer",
]

TEST_FILES = ("tests.rs", "stub.rs", "test_macros.rs")


def production(source):
    lines = source.split("\n")
    out, i = [], 0
    while i < len(lines):
        if (lines[i].startswith("#[cfg(test)]") and i + 1 < len(lines)
                and re.match(r"(pub(\(crate\))? )?mod \w+ \{", lines[i + 1])):
            i += 2
            while i < len(lines) and lines[i] != "}":
                i += 1
            i += 1
            continue
        out.append(lines[i])
        i += 1
    return "\n".join(out)


def count_spaces(space):
    return 1 + sum(count_spaces(child) for child in space["spaces"])


def functions(space):
    if space["kind"] == "function":
        yield space
    for child in space["spaces"]:
        yield from functions(child)


def area(path):
    if path == "recording/import.rs":
        return "import"
    top = path.split("/")[0]
    return {"recording": "recording", "epg": "epg", "timeshift": "timeshift",
            "sqlite": "sqlite", "sqlite.rs": "sqlite"}.get(top, "other")


def measure(repository, commit, patch):
    with tempfile.TemporaryDirectory() as tree:
        archive = subprocess.run(["git", "-C", repository, "archive", commit], check=True,
                                 capture_output=True).stdout
        subprocess.run(["tar", "-x", "-C", tree], input=archive, check=True)
        if patch:
            with open(Path(repository) / "bench/results" / patch, "rb") as f:
                subprocess.run(["patch", "-s", "-p1", "-d", tree], stdin=f, check=True)
        source = Path(tree) / "mirakc-core/src"
        areas = collections.defaultdict(collections.Counter)
        for path in sorted(source.rglob("*.rs")):
            if path.name in TEST_FILES:
                continue
            path.write_text(production(path.read_text()))
            name = str(path.relative_to(source))
            output = subprocess.run(["rust-code-analysis-cli", "-m", "-O", "json", "-p", str(path)],
                                    check=True, capture_output=True, text=True).stdout
            if not output.strip():
                continue
            unit = json.loads(output)
            for key in (area(name), "total"):
                counter = areas[key]
                # Each space adds 1 to the cyclomatic complexity, which isn't a branch.
                counter["branches"] += int(unit["metrics"]["cyclomatic"]["sum"] - count_spaces(unit))
                counter["cognitive"] += int(unit["metrics"]["cognitive"]["sum"])
                for function in functions(unit):
                    value = int(function["metrics"]["cognitive"]["sum"])
                    counter["functions"] += 1
                    counter["over15"] += value > 15
                    counter["max"] = max(counter["max"], value)
        manager = (source / "recording/mod.rs").read_text()
        calls = {name: len(re.findall(rf"(\.|::){name}\(", manager)) for name in SYNC_CALLS}
        return {"areas": areas, "calls": calls}


if __name__ == "__main__":
    repository = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../..")
    print(json.dumps({name: measure(repository, commit, patch)
                      for name, commit, patch in VERSIONS}, indent=1))
