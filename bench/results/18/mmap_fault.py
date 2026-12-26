#!/usr/bin/env python3
"""What happens when a page of the database of the EPG can't be read, mirakc #18 D7.

usage: mmap_fault.py <bench dir of trial-sqlite> <mirakc>

The database is truncated while the server runs, in order to stand in for an I/O error, and the
web API is requested.  EPG_SQLITE="cache-size=<bytes>,mmap-size=<bytes>" sets the database.
"""
import json
import os
import shutil
import sqlite3
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / "harness"))
import run  # noqa: E402

binary = sys.argv[2]
os.environ["RUST_LOG"] = "info"
workdir = Path(tempfile.mkdtemp())
args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"), "--schedules", "10",
                       "--records", "100", "--port", "40989", "--base-time",
                       str(int(time.time() // 60) * 60000)])
root = workdir / "root"
expected = run.prepare(args, root)
server = run.Server(args, root, args.port)
try:
    run.wait_ready(server, expected, 60)
    server.wait_until(lambda: any("mirakc_core::epg" in l and "Saved schedules" in l
                                  for l in server.log_path.read_text(errors="replace").splitlines()), 90)
finally:
    server.stop()
args.epg_fresh = True
server = run.Server(args, root, args.port)


def request(path):
    try:
        return server.request("GET", path)[0]
    except Exception as err:  # the server may have gone
        return type(err).__name__


try:
    run.wait_ready(server, expected, 60)
    database = root / "cache" / "epg.sqlite3"
    program_id = json.loads(server.request("GET", "/api/programs")[1])[-1]["id"]
    result = {"settings": os.environ.get("EPG_SQLITE", ""), "size": database.stat().st_size}
    # While the WAL is empty, the size of the database is taken from the file, and SQLite reports
    # a corrupted database without reading the lost pages.  A small write keeps the size.
    writer = sqlite3.connect(database)
    writer.execute("INSERT OR IGNORE INTO meta (key) VALUES ('fault-test')")
    writer.commit()
    result["before"] = request("/api/programs")
    os.truncate(database, 8192)
    result["/api/programs"] = request("/api/programs")
    result["/api/programs/{id}"] = request(f"/api/programs/{program_id}")
    time.sleep(1)
    result["/api/version"] = request("/api/version")
    state = run.read_text(f"/proc/{server.pid}/stat")
    result["process state"] = state.rsplit(")", 1)[1].split()[0] if state else "gone"
    process = getattr(server, "process", None) or getattr(server, "proc", None)
    result["exit status"] = process.poll() if process else "unknown"
    log = server.log_path.read_text(errors="replace")
    result["errors logged"] = sorted({l.split("ERROR", 1)[1][:160] for l in log.splitlines() if "ERROR" in l})[:4]
finally:
    try:
        server.stop()
    except Exception as err:
        result["stop"] = str(err)[:200]
print(json.dumps(result))
shutil.rmtree(workdir, ignore_errors=True)
