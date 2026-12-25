#!/usr/bin/env python3
"""Compares the GET responses of the recording API of A' and B on the same fixture.

usage: api_compare.py <mirakc of A'> <mirakc of B>
Lists are compared regardless of the order, and the paths whose order differs are printed.
"""
import json, shutil, sys, tempfile, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "harness"))
import run
base = str(int(time.time() // 60) * 60000)
B = ["--storage", "sqlite", "--sqlite", "journal-mode=wal", "--sqlite", "synchronous=full"]
def collect(binary, extra):
    workdir = Path(tempfile.mkdtemp())
    args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"), "--schedules", "1000",
                           "--records", "10000", "--port", "40996", "--base-time", base] + extra)
    root = workdir / "root"; expected = run.prepare(args, root)
    server = run.Server(args, root, args.port)
    def get(p):
        s, body = server.request("GET", p)
        return s, json.loads(body) if body else None
    try:
        run.wait_ready(server, expected, 120)
        time.sleep(5)
        out = {p: get(p) for p in ["/api/recording/schedules", "/api/recording/history", "/api/recording/records"]}
        ids = [r["id"] for r in out["/api/recording/records"][1]]
        ids = sorted(ids)[::500]
        for i in ids:
            out["/api/recording/records/" + i] = get("/api/recording/records/" + i)
        out["missing"] = get("/api/recording/records/0000000000000000_00000000")[0]
        return out
    finally:
        server.stop()
def norm(v):
    status, body = v if isinstance(v, tuple) else (v, None)
    if isinstance(body, list):
        body = sorted(body, key=lambda x: json.dumps(x, sort_keys=True))
    return status, body
a = collect(sys.argv[1], [])
b = collect(sys.argv[2], B)
assert a.keys() == b.keys()
bad = [k for k in a if norm(a[k]) != norm(b[k])]
for k in a:
    if norm(a[k]) == norm(b[k]) and a[k] != b[k]:
        print("order differs", k)
print("paths", len(a), "different", len(bad), bad[:5])
print({k: (v[0], len(v[1])) for k, v in b.items() if isinstance(v, tuple) and isinstance(v[1], list)})
