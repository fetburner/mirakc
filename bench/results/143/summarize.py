#!/usr/bin/env python3
"""Judges the runs of matrix.sh by budgets.md.

    summarize.py <out directory of matrix.sh>

One JSON object for each run is written to the standard output.
"""

import json
import sys
from pathlib import Path


def percentile(values, q):
    values = sorted(values)
    return values[min(len(values) - 1, int(q * len(values)))] if values else None


def run_of(directory):
    trials = [json.loads(line) for line in (directory / "trials.jsonl").read_text().splitlines()]
    samples = [json.loads(line) for line in
               Path(f"{directory}.samples.jsonl").read_text().splitlines()]
    server = max(samples, key=lambda s: s["uptime_s"])
    if not (directory / "summary.md").exists():  # the run stopped before the end
        return {"run": directory.name, "passed": False, "failed_checks": ["did_not_finish"],
                "server": server}
    summary = (directory / "summary.md").read_text()
    failures = summary.split("## Recording integrity", 1)[1].strip().splitlines()

    latencies = {}
    recording = {}
    for t in trials:
        name = t["scenario"].split(" (")[0]
        if t["metric"] == "latency":
            latencies.setdefault(name, []).append(t["value"])
        elif t["metric"] in ("value", None):
            continue
        else:
            recording.setdefault(t["metric"], []).append(t["value"])

    api = {name: {"n": len(v), "p50": percentile(v, 0.5), "p99": percentile(v, 0.99),
                  "max": max(v)}
           for name, v in sorted(latencies.items())}
    start_delay = max(recording.get("start_delay", [0]))
    checks = {
        "oom": server["oom_kills"] == 0 and server["alive_at_stop"] and not server["panics"],
        "recording": failures[0].startswith("PASS")
                     or all(": GET " in f or " GET " in f for f in failures[1:] if f),
        "start_delay": start_delay <= 1000,
        "by_one": all(api[n]["p99"] <= 100
                      for n in ("program_by_id", "programs_by_service", "record_by_id")),
        "programs_all": api["programs_all"]["p50"] <= 500,
        "records_list": api["records_list"]["p99"] <= 500,
        "collection": (server["collection_ms_max"] or 0) <= 10_000
                      and server["collections"] > 0,
        "errors": server["locked"] == 0 and not any("GET " in f or "POST " in f or "DELETE " in f
                                                    for f in failures[1:]),
    }
    return {
        "run": directory.name,
        "passed": all(checks.values()),
        "failed_checks": [k for k, v in checks.items() if not v],
        "failures": [f for f in failures if f.startswith("-")][:10],
        "api_ms": api,
        "start_delay_ms_max": start_delay,
        "recording": {k: (max(v) if k == "cgroup_current" or "delay" in k else sum(v))
                      for k, v in recording.items()},
        "server": server,
    }


for directory in sorted(Path(sys.argv[1]).iterdir()):
    if directory.is_dir():
        try:
            print(json.dumps(run_of(directory)))
        except (OSError, KeyError, IndexError, ValueError) as err:
            print(json.dumps({"run": directory.name, "passed": False, "error": repr(err)}))
