#!/usr/bin/env python3
"""Aggregates the results of bench/compare.py and judges B against the tolerances of #25.

usage: aggregate.py [DIR]   (DIR/<measurement>/{env.json,summary.md}; DIR is this directory by default)
"""
import collections
import glob
import json
import os
import re
import statistics
import sys

root = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__))
# (arch, env without round, config) -> {round: {(scenario, metric): value}}
data = collections.defaultdict(dict)
integrity = collections.defaultdict(dict)
sizes = collections.defaultdict(set)
missing = []
for d in sorted(os.path.dirname(p) for p in glob.glob(f"{root}/*/env.json")):
    name = os.path.basename(d)[17:]
    m = re.match(r"(.+?)-(x86_64|aarch64)-(.+?)(?:-r(\d))?$", name)
    config, arch, env, rnd = m[1], m[2], m[3], int(m[4] or 1)
    meta = json.load(open(f"{d}/env.json"))
    sizes[(arch, config)].add(meta["binary"]["size"])
    try:
        text = open(f"{d}/summary.md").read()
    except FileNotFoundError:
        missing.append(os.path.basename(d))
        continue
    values = {}
    for line in text.splitlines():
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) == 7 and cells[6].isdigit():
            values[(cells[0], cells[1])] = float(cells[3])
    data[(arch, env, config)][rnd] = values
    if "## Recording integrity" in text:
        verdict = text.split("## Recording integrity")[1].strip().split()[0]
        integrity[(arch, env, config)][rnd] = verdict


def rule(scenario, metric, base):
    """(kind, allowance) or None.  B passes if B - A' <= allowance (stop_delay: >=)."""
    if metric in ("peak_rss",) and scenario == "whole_run" or metric == "pss" and scenario == "idle":
        return ("max", 8 * 2**20)
    if scenario == "startup" and metric == "data_ready p50":
        return ("max", max(0.2 * base, 200))
    if metric == "latency p99":
        return ("max", max(0.2 * base, 5))
    if metric == "cpu_ms":
        return ("max", 0.1 * base)
    if metric in ("file_write_bytes", "syscall_fsync"):
        return ("max", 0)
    if metric == "start_delay p50":
        return ("max", 50)
    if metric == "start_delay max":
        return ("max", 200)
    if metric == "stop_delay p50":
        return ("min", -100)
    if metric.startswith("lost_packets"):
        return ("max", 0)
    return None


spreads = {}


def write_timed(scenario, metric):
    """The time of an operation which writes to the storage.  The runners mount the file system
    with `nobarrier`, so docs/sqlite-evaluation.md doesn't allow comparing these."""
    if scenario == "startup":
        return metric.startswith("data_ready")
    if metric.startswith("start_delay"):
        return True
    return metric.startswith("latency") and scenario.startswith(("schedule_add", "schedule_delete", "record_delete"))


def judge(arch, env, config):
    """[(scenario, metric, verdict, median A', median B, median diff, spread, allowance, n)]"""
    a, b = data.get((arch, env, "A-prime"), {}), data.get((arch, env, config), {})
    rounds = sorted(set(a) & set(b))
    keys = sorted({k for r in set(a) | set(b) for k in {**a.get(r, {}), **b.get(r, {})}})
    out = []
    for key in keys:
        pairs = [(a[r][key], b[r][key]) for r in rounds if key in a[r] and key in b[r]]
        base = statistics.median(p[0] for p in pairs) if pairs else None
        if rule(*key, base or 0) is None:
            continue
        # The timings and the memory under strace mean nothing.
        if env == "syscalls" and key[1] not in ("file_write_bytes", "syscall_fsync"):
            continue
        if write_timed(*key):
            out.append((*key, "使えない", None, None, None, None, None, 0))
            continue
        if not pairs:
            out.append((*key, "欠測", None, None, None, None, None, 0))
            continue
        kind, allow = rule(*key, base)
        diffs = [y - x for x, y in pairs]
        med, spread = statistics.median(diffs), max(diffs) - min(diffs)
        ok = med <= allow if kind == "max" else med >= allow
        needed = 1 if env == "syscalls" else 5
        if len(pairs) < needed:
            verdict = "欠測"
        elif allow != 0 and spread > abs(allow):
            within = sum(d <= allow if kind == "max" else d >= allow for d in diffs)
            verdict = "判定できない"
            spreads[(arch, env, config, key)] = (
                "全回が許容内" if within == len(diffs) else "全回が超過" if within == 0 else "回で割れる")
        else:
            verdict = "合格" if ok else "超過"
        out.append((*key, verdict, base, statistics.median(p[1] for p in pairs), med, spread, allow, len(pairs)))
    return out


ARCHS = ["x86_64", "aarch64"]
ENVS = ["small", "large", "small-mem256m", "large-mem256m", "large-rec", "large-rec-mem256m",
        "large-rec-writes", "syscalls"]
CONFIGS = ["A", "A-prime", "B-wal", "B-delete"]

print("## 測れた回数（5 回中。syscalls は 1 回中）\n")
print("| 条件 | " + " | ".join(f"{arch} {c}" for arch in ARCHS for c in CONFIGS) + " |")
print("|---" * 9 + "|")
for env in ENVS:
    print(f"| {env} | " + " | ".join(
        str(len(data.get((arch, env, c), {}))) for arch in ARCHS for c in CONFIGS) + " |")
print("\n## 録画の整合性（PASS の回数 / 測れた回数）\n")
for (arch, env, config), verdicts in sorted(integrity.items()):
    if any(v != "PASS:" for v in verdicts.values()):
        print(f"- 不合格あり: {arch} {env} {config}: {verdicts}")
total = sum(len(v) for v in integrity.values())
passed = sum(v == "PASS:" for x in integrity.values() for v in x.values())
print(f"- 全体: {passed} / {total} PASS")
print("\n## バイナリサイズ (bytes)\n")
for key in sorted(sizes):
    print("-", *key, sorted(sizes[key]))

for config in ("B-wal", "B-delete"):
    print(f"\n## 判定: {config} - A'（数は項目の数）\n")
    print("| CPU | 条件 | 合格 | 超過 | 判定できない | 欠測 | 使えない（nobarrier） |\n|---|---|---|---|---|---|---|")
    rows = {}
    for arch in ARCHS:
        for env in ENVS:
            rows[(arch, env)] = judge(arch, env, config)
            c = collections.Counter(r[2] for r in rows[(arch, env)])
            print(f"| {arch} | {env} | {c['合格']} | {c['超過']} | {c['判定できない']} | {c['欠測']} | {c['使えない']} |")
    print(f"\n### {config}: 「判定できない」の内訳（参考。合否の規則には含まれない）\n")
    print("| CPU | 条件 | 全回が許容内 | 全回が超過 | 回で割れる |\n|---|---|---|---|---|")
    for arch in ARCHS:
        for env in ENVS:
            c = collections.Counter(v for k, v in spreads.items() if k[:3] == (arch, env, config))
            if c:
                print(f"| {arch} | {env} | {c['全回が許容内']} | {c['全回が超過']} | {c['回で割れる']} |")
    for wanted in ("超過", "判定できない"):
        print(f"\n### {config}: {wanted}\n")
        print("| CPU | 条件 | scenario | metric | A' | B | 差の中央値 | 差の幅 | 許容 | n |\n" + "|---" * 10 + "|")
        for (arch, env), result in rows.items():
            for s, m, v, x, y, med, spread, allow, n in result:
                if v == wanted:
                    f = lambda z: f"{z / 2**20:.1f} MiB" if m in ("peak_rss", "pss") else f"{z:,.1f}"
                    print(f"| {arch} | {env} | {s} | {m} | {f(x)} | {f(y)} | {f(med)} | {f(spread)} | {f(allow)} | {n} |")

print("\n## 主な値（各回の中央値 [最小–最大]（回数）。- は測れず。メモリは MiB、バイト数は bytes、時間は ms）\n")
print("「起動」「予約追加」「録画開始」の時間は書き込みを伴うので、この runner（nobarrier）では比較に使わない。\n")
KEYS = [("startup", "data_ready p50"), ("idle", "pss"), ("whole_run", "peak_rss"),
        ("whole_run", "cpu_ms"), ("schedule_add", "latency p99"), ("records_list", "latency p99"),
        ("schedule_add", "file_write_bytes"), ("schedule_add", "syscall_fsync"),
        ("recording", "start_delay p50"), ("recording", "start_delay max"),
        ("recording", "stop_delay p50"), ("recording", "lost_packets max")]
for arch in ARCHS:
    for env in ENVS:
        lines = []
        for key in KEYS:
            cells = []
            for c in CONFIGS:
                v = [r[key] for r in data.get((arch, env, c), {}).values() if key in r]
                unit = 2**20 if key[1] in ("pss", "peak_rss") else 1
                m, low, high = (f(v) / unit for f in (statistics.median, min, max)) if v else (0, 0, 0)
                cells.append(f"{m:,.1f} [{low:,.1f}–{high:,.1f}] ({len(v)})" if v else "-")
            if any(x != "-" for x in cells):
                lines.append(f"| {key[0]} {key[1]} | " + " | ".join(cells) + " |")
        print(f"\n### {arch} {env}\n\n| 項目 | A | A' | B-wal | B-delete |\n|---|---|---|---|---|")
        print("\n".join(lines))

select = sorted(k for k in data if k[1].startswith("select"))
print("\n## 設定の計測（B のみ、各 1 回）\n")
for arch in ARCHS:
    for env, keys in (("select", [("startup", "data_ready p50"), ("idle", "pss"), ("whole_run", "peak_rss"),
                                  ("whole_run", "cpu_ms"), ("schedule_add", "latency p99"),
                                  ("records_list", "latency p99"), ("schedule_add", "file_write_bytes"),
                                  ("schedule_add", "syscall_fsync")]),
                      ("select-rec", [("recording", "start_delay p50"), ("recording", "start_delay max"),
                                      ("recording", "lost_packets max"), ("schedule_add (recording)", "latency p99"),
                                      ("whole_run", "peak_rss")])):
        configs = [c for a, e, c in select if a == arch and e == env]
        print(f"\n### {arch} {env}\n\n| 項目 | " + " | ".join(configs) + " |")
        print("|---" * (len(configs) + 1) + "|")
        for key in keys:
            cells = [data[(arch, env, c)][1].get(key) for c in configs]
            unit = 2**20 if key[1] in ("pss", "peak_rss") else 1
            print(f"| {key[0]} {key[1]} | " + " | ".join("-" if v is None else f"{v / unit:,.1f}" for v in cells) + " |")

print("\n## summary.md のない計測（途中で失敗した回）\n")
for name in missing:
    print("-", name)
