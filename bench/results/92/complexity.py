#!/usr/bin/env python3
"""Compares the complexity of the saving of the programs between two commits:
complexity.py > complexity.json

Needs `rust-code-analysis-cli` 0.0.25.  `#[cfg(test)]` modules are removed.  The functions are the
same as in the measurement of #34.
"""

import collections
import json
import re
import subprocess
import tempfile
from pathlib import Path

VERSIONS = [("trial-sqlite", "8d317774"), ("poc", "09f34fe9")]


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


def metrics(space):
    return {
        # Each space adds 1 to the cyclomatic complexity, which isn't a branch.
        "branches": int(space["metrics"]["cyclomatic"]["sum"] - count_spaces(space)),
        "cognitive": int(space["metrics"]["cognitive"]["sum"]),
    }


def measure(repository, commit):
    with tempfile.TemporaryDirectory() as tree:
        path = Path(tree) / "store.rs"
        source = subprocess.run(
            ["git", "-C", repository, "show", f"{commit}:mirakc-core/src/epg/store.rs"],
            check=True, capture_output=True, text=True).stdout
        path.write_text(production(source))
        output = subprocess.run(["rust-code-analysis-cli", "-m", "-O", "json", "-p", str(path)],
                                check=True, capture_output=True, text=True).stdout
        unit = json.loads(output)
        result = {"store.rs": metrics(unit)}
        lines = path.read_text().split("\n")
        for function in functions(unit):
            if function["name"] == "write_programs":
                body = lines[function["start_line"] - 1:function["end_line"]]
                result["write_programs"] = dict(metrics(function), lines=sum(
                    1 for line in body if line.strip() and not line.strip().startswith("//")))
        return result


if __name__ == "__main__":
    repository = Path(__file__).resolve().parents[3]
    print(json.dumps({name: measure(str(repository), commit) for name, commit in VERSIONS}, indent=1))
