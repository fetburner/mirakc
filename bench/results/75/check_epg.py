#!/usr/bin/env python3
"""Checks that the EPG of a configuration of mirakc #75 is the same as that of A'.

usage: check_epg.py <bench dir of trial-sqlite> <mirakc of A'> <mirakc to check>

Both servers collect the same fixture, switch to the updated EIT, and are restarted without the
jobs.  Then the one to check is killed at random times while it collects and saves.  After each
kill, it's restarted without the jobs, and the programs of every service have to be either the
ones of the first EIT or the ones of the updated EIT, as A' returned them.
"""
import json
import os
import random
import shutil
import signal
import sqlite3
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import run  # noqa: E402

base_time = str(int(time.time() // 60) * 60000)
os.environ["RUST_LOG"] = "info"


def prepare(binary, port):
    workdir = Path(tempfile.mkdtemp())
    args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"),
                           "--schedules", "10", "--records", "100", "--port", str(port),
                           "--base-time", base_time])
    root = workdir / "root"
    expected = run.prepare(args, root)
    config = json.loads((root / "config.yml").read_text())
    config["jobs"]["update-schedules"]["schedule"] = "*/8 * * * * * *"
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    return args, root, expected


def programs(server):
    body = json.loads(server.request("GET", "/api/programs")[1])
    return sorted(body, key=lambda p: p["id"])


def by_service(body):
    services = {}
    for program in body:
        services.setdefault((program["networkId"], program["serviceId"]), []).append(program)
    return services


def observe(binary, port):
    args, root, expected = prepare(binary, port)
    seen = {}
    server = run.Server(args, root, port)
    try:
        run.wait_ready(server, expected, 60)
        # "Saved schedules" of the recording and of the EPG.
        epg = lambda n: server.wait_until(
            lambda: sum("mirakc_core::epg" in l and "Saved schedules" in l
                        for l in server.log_path.read_text(errors="replace").splitlines()) >= n, 120)
        epg(2)
        seen["collected"] = programs(server)
        (root / "use-updated-eit").touch()
        epg(4)
        seen["updated"] = programs(server)
    finally:
        server.stop()
    args.epg_fresh = True
    server = run.Server(args, root, port)
    try:
        run.wait_ready(server, expected, 60)
        time.sleep(2)
        seen["restarted"] = programs(server)
    finally:
        server.stop()
    return args, root, expected, seen


def main():
    *_, a = observe(sys.argv[2], 40991)
    args, root, expected, c = observe(sys.argv[3], 40992)
    for key in a:
        print(f"{key}: A' {len(a[key])} programs, checked {len(c[key])} programs, "
              f"{'the same' if a[key] == c[key] else 'DIFFERENT'}")
    print("the updated EIT differs from the first one:", a["collected"] != a["updated"])
    versions = [by_service(a["collected"]), by_service(a["updated"])]

    db = root / "cache" / "epg.sqlite3"
    args.binary = sys.argv[3]
    random.seed(1)
    flag = root / "use-updated-eit"
    before_saved, integrity, mismatched, broken = 0, set(), [], 0
    mixed = 0
    trials = int(os.environ.get("TRIALS", "20"))
    for trial in range(trials):
        flag.unlink() if flag.exists() else flag.touch()
        args.epg_fresh = False
        server = run.Server(args, root, 40992)
        # The startup job collects the other EIT and saves it.  Kill it around that.
        time.sleep(random.uniform(0.3, 1.2))
        os.killpg(server.pid, signal.SIGKILL)
        server.process.wait()
        log = server.log_path.read_text(errors="replace")
        before_saved += not any("mirakc_core::epg" in l and "Saved schedules" in l
                                for l in log.splitlines())
        server.cgroup.close()
        server.log.close()
        if db.exists():
            conn = sqlite3.connect(db)
            integrity.add(conn.execute("PRAGMA integrity_check").fetchone()[0])
            conn.close()
        args.epg_fresh = True
        server = run.Server(args, root, 40992)
        try:
            run.wait_ready(server, expected, 60)
            time.sleep(1)
            seen = by_service(programs(server))
            log = server.log_path.read_text(errors="replace")
            broken += "Remove the database" in log or "Ignore a broken" in log
        finally:
            server.stop()
        found = set()
        for service in versions[0]:
            matches = [i for i, v in enumerate(versions) if seen.get(service) == v[service]]
            if not matches:
                mismatched.append((trial, service, len(seen.get(service, []))))
                if "DUMP" in os.environ:
                    with open(os.environ["DUMP"], "a") as f:
                        f.write(json.dumps([trial, service, seen.get(service, []),
                                            [v[service] for v in versions]]) + "\n")
            elif len(matches) == 1:
                found.add(matches[0])
        mixed += len(found) == 2
    print(f"killed {trials} times: {before_saved} before 'Saved schedules', integrity {integrity}, "
          f"removed or broken data {broken}, trials with services of both versions {mixed}, "
          f"services which are neither version {len(mismatched)} {mismatched[:5]}")


main()
