#!/usr/bin/env python3
"""Runs bench/harness/recording.py while the EPG is collected and saved every 10 s (mirakc #16 and #74).

usage: record_while_saving.py <bench dir of trial-sqlite> <count file> <arguments of recording.py>
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import recording  # noqa: E402
import run  # noqa: E402

count_file = Path(sys.argv[2])
sys.argv = [sys.argv[0]] + sys.argv[3:]
prepare, stop = run.prepare, run.Server.stop


def prepare_with_saves(args, root):
    expected = prepare(args, root)
    config = json.loads((root / "config.yml").read_text())
    config["jobs"]["update-schedules"]["schedule"] = "*/10 * * * * * *"
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    return expected


def stop_and_count(server):
    text = server.log_path.read_text(errors="replace")
    with count_file.open("a") as f:
        print("EPG saves", sum("mirakc_core::epg" in l and "Saved schedules" in l for l in text.splitlines()), file=f)
    return stop(server)


run.prepare, run.Server.stop = prepare_with_saves, stop_and_count
recording.main()
