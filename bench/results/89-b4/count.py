#!/usr/bin/env python3
"""Counts the lines which keep the unsaved changes of the schedules and retry to save them (#89).

    count.py

It reads `mirakc-core/src/recording` of the commit 2ff8da63.
"""

import re
import subprocess
from pathlib import Path

COMMIT = "2ff8da63"


def show(path):
    repository = Path(__file__).resolve().parents[3]
    return subprocess.run(["git", "-C", repository, "show", f"{COMMIT}:{path}"], check=True,
                          capture_output=True, text=True).stdout


def block(source, pattern):
    """The number of lines of the item which starts at the first line matching `pattern`."""
    lines = source.split("\n")
    start = next(i for i, line in enumerate(lines) if re.search(pattern, line))
    depth, opened = 0, False
    for i in range(start, len(lines)):
        depth += lines[i].count("{") - lines[i].count("}")
        opened |= "{" in lines[i]
        if opened and depth == 0:
            return i - start + 1
    raise ValueError(pattern)


def main():
    manager = show("mirakc-core/src/recording/mod.rs")
    store = show("mirakc-core/src/recording/store.rs")
    total = 0
    for name, source, pattern in (
            ("commit_or_retry", manager, r"async fn commit_or_retry"),
            ("commit", manager, r"async fn commit\("),
            ("SaveSchedules handler", manager, r"Handler<SaveSchedules> for"),
            ("emit_pending_events", manager, r"async fn emit_pending_events"),
            ("enum PendingEvent", manager, r"^enum PendingEvent"),
            ("has_unsaved_changes", manager, r"fn has_unsaved_changes"),
            ("struct Schedules", store, r"^pub\(super\) struct Schedules"),
            ("impl Deref for Schedules", store, r"impl Deref for Schedules"),
            ("impl Schedules", store, r"^impl Schedules")):
        lines = block(source, pattern)
        total += lines
        print(f"{name}: {lines}")
    print(f"total: {total}")
    print("calls of commit_or_retry:", len(re.findall(r"\.commit_or_retry\(", manager)))
    print("pending_events.push:", len(re.findall(r"pending_events\s*\.\s*push\(", manager)))
    print("lines of mod.rs and store.rs:", manager.count("\n") + store.count("\n"))


if __name__ == "__main__":
    main()
