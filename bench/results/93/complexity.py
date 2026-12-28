#!/usr/bin/env python3
"""Compares the complexity of `mirakc-core/src/epg` between two commits: complexity.py > complexity.json

Needs `rust-code-analysis-cli` 0.0.25.  Only the production code is measured: test files and
`#[cfg(test)]` modules are removed.  The functions are the same as in the measurement of #34.
"""

import collections
import json
import re
import subprocess
import tempfile
from pathlib import Path

VERSIONS = [("trial-sqlite", "8d317774"), ("poc", "a8834d5a")]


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


def measure(repository, commit):
    with tempfile.TemporaryDirectory() as tree:
        archive = subprocess.run(["git", "-C", repository, "archive", commit], check=True,
                                 capture_output=True).stdout
        subprocess.run(["tar", "-x", "-C", tree], input=archive, check=True)
        total = collections.Counter()
        files = {}
        for path in sorted((Path(tree) / "mirakc-core/src/epg").glob("*.rs")):
            if path.name == "stub.rs":
                continue
            path.write_text(production(path.read_text()))
            output = subprocess.run(["rust-code-analysis-cli", "-m", "-O", "json", "-p", str(path)],
                                    check=True, capture_output=True, text=True).stdout
            unit = json.loads(output)
            counter = collections.Counter()
            # Each space adds 1 to the cyclomatic complexity, which isn't a branch.
            counter["branches"] = int(unit["metrics"]["cyclomatic"]["sum"] - count_spaces(unit))
            counter["cognitive"] = int(unit["metrics"]["cognitive"]["sum"])
            counter["functions"] = sum(1 for _ in functions(unit))
            counter["lines"] = sum(
                1 for line in path.read_text().split("\n")
                if line.strip() and not line.strip().startswith("//")
            )
            total += counter
            files[path.name] = counter
        return {"epg": total, "files": files}


if __name__ == "__main__":
    repository = Path(__file__).resolve().parents[3]
    print(json.dumps({name: measure(str(repository), commit) for name, commit in VERSIONS}, indent=1))
