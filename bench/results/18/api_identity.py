#!/usr/bin/env python3
"""Compares the web API of programs of two builds of mirakc (#18, #75).

usage: api_identity.py <bench dir of trial-sqlite> <mirakc of A'> <mirakc to check>

`/api/programs`, every `/api/services/{id}/programs` and every `/api/programs/{id}` are compared
after a collection, after a collection of the updated EIT and after a restart.
"""
import json
import os
import shutil
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import run  # noqa: E402

base_time = str(int(time.time() // 60) * 60000)
os.environ["RUST_LOG"] = "info"


def get(server, path):
    status, body = server.request("GET", path)
    return status, json.loads(body)


def snapshot(server):
    status, programs = get(server, "/api/programs")
    assert status == 200
    services = get(server, "/api/services")[1]
    return {
        "/api/programs": sorted(programs, key=lambda p: p["id"]),
        "/api/services/{id}/programs": {
            s["id"]: get(server, f"/api/services/{s['id']}/programs") for s in services},
        "/api/programs/{id}": {p["id"]: get(server, f"/api/programs/{p['id']}") for p in programs},
    }


def observe(binary, port):
    workdir = Path(tempfile.mkdtemp())
    args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"),
                           "--schedules", "10", "--records", "100", "--port", str(port),
                           "--base-time", base_time])
    root = workdir / "root"
    expected = run.prepare(args, root)
    config = json.loads((root / "config.yml").read_text())
    config["jobs"]["update-schedules"]["schedule"] = "*/40 * * * * * *"
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    seen = {}
    server = run.Server(args, root, port)

    def saved(n):
        server.wait_until(
            lambda: sum("mirakc_core::epg" in l and "Saved schedules" in l
                        for l in server.log_path.read_text(errors="replace").splitlines()) >= n, 200)
        time.sleep(1)

    try:
        run.wait_ready(server, expected, 60)
        saved(2)
        seen["collected"] = snapshot(server)
        (root / "use-updated-eit").touch()
        saved(4)
        seen["updated"] = snapshot(server)
    finally:
        server.stop()
    args.epg_fresh = True
    server = run.Server(args, root, port)
    try:
        run.wait_ready(server, expected, 60)
        time.sleep(2)
        seen["restarted"] = snapshot(server)
    finally:
        server.stop()
    shutil.rmtree(workdir, ignore_errors=True)
    return seen


a = observe(sys.argv[2], 40993)
c = observe(sys.argv[3], 40994)
for phase in a:
    for endpoint in a[phase]:
        print(f"{phase} {endpoint}: {len(a[phase][endpoint])} and {len(c[phase][endpoint])} entries, "
              f"{'the same' if a[phase][endpoint] == c[phase][endpoint] else 'DIFFERENT'}")
print("the updated EIT differs from the first one:",
      a["collected"]["/api/programs"] != a["updated"]["/api/programs"])
