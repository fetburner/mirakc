import json, sys, statistics as s
rows = [json.loads(l) for l in open(sys.argv[1])]
for sc in dict.fromkeys(r["scenario"] for r in rows):
    print(sc)
    base = {r["round"]: r for r in rows if r["scenario"] == sc and r["config"] == "base"}
    for c in dict.fromkeys(r["config"] for r in rows):
        rs = [r for r in rows if r["scenario"] == sc and r["config"] == c]
        cpu = " ".join("%+.1f%%" % (100 * (r["cpu_us"] / base[r["round"]]["cpu_us"] - 1)) for r in rs)
        med = 100 * (s.median(r["cpu_us"] / base[r["round"]]["cpu_us"] for r in rs) - 1)
        wall = 100 * (s.median(r["wall_us"] / base[r["round"]]["wall_us"] for r in rs) - 1)
        print("  %-7s cpu %9.1f %+.1f%% (%s) wall %9.1f %+.1f%%" % (
            c, s.median(r["cpu_us"] for r in rs), med, cpu, s.median(r["wall_us"] for r in rs), wall))
