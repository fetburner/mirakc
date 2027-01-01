#!/usr/bin/env python3
"""Summarizes the output of measure.py: the median of the rounds for each configuration.

    summarize.py <runs.jsonl>...
"""

import json
import statistics
import sys

ARCHS = ["d3", "rw", "one", "blocking", "actor"]
METRICS = {
    "program_by_id": ["cpu_us", "p50_us", "p99_us"],
    "programs_by_service": ["cpu_us", "p50_us", "p99_us"],
    "programs_all": ["cpu_us", "p50_us"],
    "by_id_during_all": ["count", "p50_us", "p99_us", "max_us", "errors"],
    "all_during_by_id": ["count", "p50_us", "errors"],
    "by_id_during_collect": ["p50_us", "p99_us", "max_us", "not_ok", "log_errors", "busy"],
    "memory": ["idle_pss_kib", "pss_kib", "peak_rss_kib", "idle_threads", "data_ready_ms"],
    "memory_limited": ["idle_pss_kib", "pss_kib", "peak_rss_kib", "clean_stop"],
}


def main():
    for path in sys.argv[1:]:
        print(f"== {path}")
        with open(path) as f:
            rows = [json.loads(line) for line in f]
        digests = {r["sha256"] for r in rows if r["scenario"] == "digest"}
        if digests:
            print(f"distinct digests of the responses: {len(digests)}")
        for mode in ["wal", "delete"]:
            for scenario, metrics in METRICS.items():
                group = {
                    arch: [r for r in rows if r["scenario"] == scenario and r["arch"] == arch
                           and r["journal_mode"] == mode]
                    for arch in ARCHS
                }
                if not group["d3"]:
                    continue
                for metric in metrics:
                    values = []
                    for arch in ARCHS:
                        median = statistics.median(r[metric] for r in group[arch])
                        values.append(f"{arch}={median:g}")
                    print(mode, scenario, metric, *values)
                if scenario == "by_id_during_collect":
                    values = []
                    for arch in ARCHS:
                        jobs = [v for r in group[arch] for v in r["collect_ms"]]
                        values.append(f"{arch}={statistics.median(jobs):g}")
                    print(mode, scenario, "collect_ms", *values)
                if scenario == "memory":
                    print(mode, "pss_kib of each round",
                          *[f"{a}={[r['pss_kib'] for r in group[a]]}" for a in ARCHS])


if __name__ == "__main__":
    main()
