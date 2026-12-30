#!/usr/bin/env python3
"""Summarizes api.jsonl: the change of each configuration from the baseline.

The CPU time is compared block by block, as the blocks of a round ran next to each other.
"""

import json
import sys
from collections import defaultdict
from statistics import median

rows = [json.loads(line) for line in open(sys.argv[1])]
data = defaultdict(dict)
for row in rows:
    if "config" in row:
        data[(row["scenario"], row["config"])][row["round"]] = row

configs = list(dict.fromkeys(row["config"] for row in rows if "config" in row))
for scenario in dict.fromkeys(row["scenario"] for row in rows if "config" in row):
    base = data[(scenario, "baseline")]
    print(f"\n## {scenario}")
    for config in configs:
        rounds = data[(scenario, config)]
        if scenario in ("startup", "memory"):
            keys = [k for k in rounds[0] if k not in ("config", "round", "scenario")]
            print(config, {k: median(r[k] for r in rounds.values()) for k in keys})
            continue
        ratios = {
            n: median(
                a / b for a, b in zip(r["block_cpu_us"], base[n]["block_cpu_us"])
            ) - 1
            for n, r in rounds.items()
        }
        every = [
            a / b
            for n, r in rounds.items()
            for a, b in zip(r["block_cpu_us"], base[n]["block_cpu_us"])
        ]
        line = [
            f"{config:10}",
            f"cpu {median(r['cpu_us'] for r in rounds.values()):10.1f}",
            f"{100 * (median(every) - 1):+6.1f}%",
            "rounds " + " ".join(f"{100 * v:+.1f}" for v in ratios.values()),
        ]
        for q in (50, 95, 99):
            value = median(r[f"p{q}_us"] for r in rounds.values())
            change = median(
                r[f"p{q}_us"] / base[n][f"p{q}_us"] for n, r in rounds.items()
            ) - 1
            line.append(f"p{q} {value:9.1f} {100 * change:+6.1f}%")
        print("  ".join(line))
for row in rows:
    if "response_digests" in row:
        print("\nresponse_digests", row["response_digests"])
