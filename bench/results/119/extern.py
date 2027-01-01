#!/usr/bin/env python3
"""Reads the database of the EPG from other processes while mirakc uses it (#119).

    extern.py <d3> <generated> <no-api> [--scenarios latency,permission,readers,snapshot,migration]

It runs as root, and reads as `nobody` to check the permissions.  One JSON object for each result
is written to the standard output.  Linux only.
"""

import argparse
import http.client
import json
import os
import shutil
import sqlite3
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures"),
                str(HERE.parent / "114")]

import api  # noqa: E402
import generate  # noqa: E402
import run  # noqa: E402

MIN_PROGRAMS = 15000
HOUR = 3600 * 1000
NOBODY = ["setpriv", "--reuid=65534", "--regid=65534", "--clear-groups"]

# A reader which keeps one read transaction open until it's killed.
HOLD = """
import sqlite3, sys, time
conn = sqlite3.connect("file:%s?mode=ro" % sys.argv[1], uri=True, isolation_level=None)
conn.execute("BEGIN")
conn.execute("SELECT COUNT(*) FROM programs").fetchone()
print("ready", flush=True)
time.sleep(3600)
"""

# A reader which reads all the programs again and again, and counts the failures.
LOOP = """
import sqlite3, sys, signal, time
conn = sqlite3.connect("file:%s?mode=ro" % sys.argv[1], uri=True, isolation_level=None)
counts = {"reads": 0, "errors": 0}
def stop(*_):
    print(counts["reads"], counts["errors"], flush=True)
    sys.exit(0)
signal.signal(signal.SIGTERM, stop)
print("ready", flush=True)
while True:
    try:
        rows = conn.execute("SELECT api FROM programs").fetchall()
        assert len(rows) >= 15000
        counts["reads"] += 1
    except sqlite3.OperationalError:
        counts["errors"] += 1
"""


HTTP_LOOP = """
import http.client, sys, signal
counts = {"reads": 0, "errors": 0}
def stop(*_):
    print(counts["reads"], counts["errors"], flush=True)
    sys.exit(0)
signal.signal(signal.SIGTERM, stop)
print("ready", flush=True)
while True:
    try:
        conn = http.client.HTTPConnection("127.0.0.1", int(sys.argv[2]), timeout=60)
        conn.request("GET", "/api/programs")
        response = conn.getresponse()
        body = response.read()
        assert response.status == 200 and len(body) > 1000000
        conn.close()
        counts["reads"] += 1
    except OSError:
        counts["errors"] += 1
"""


def emit(scenario, **values):
    print(json.dumps({"scenario": scenario, **values}, ensure_ascii=False), flush=True)


def db_path(root):
    return root / "cache" / "epg.sqlite3"


def wal_bytes(root):
    path = Path(f"{db_path(root)}-wal")
    return path.stat().st_size if path.exists() else 0


def files(root):
    return sorted(p.name for p in (root / "cache").iterdir() if p.name.startswith("epg.sqlite3"))


def prepare(root, binary, base_time, port):
    argv = ["--out", str(root), "--base-time", str(base_time), "--port", str(port),
            "--records", "1000", "--schedules", "100", "--epg-cache"]
    expected = generate.generate(generate.parse_args(argv))["expected"]
    run.import_fixture(
        argparse.Namespace(binary=binary, port=port, timeout=120), root, expected)


def settings(root, journal_mode="wal", schedule=None):
    path = root / "config.yml"
    config = json.loads(path.read_text())
    config["epg"].setdefault("sqlite", {})["journal-mode"] = journal_mode
    if schedule:
        config["jobs"]["update-schedules"]["schedule"] = schedule
    path.write_text(json.dumps(config, indent=2) + "\n")


def start(binary, root, port):
    server_args = argparse.Namespace(binary=binary, memory_limit=None, epg_fresh=True)
    server = run.Server(server_args, root, port)
    server.wait_until(lambda: server.request("GET", "/api/version")[0] == 200, 60)
    server.wait_until(lambda: len(get_json(server, "/api/programs")) >= MIN_PROGRAMS, 120)
    return server


def get_json(server, path):
    status, body = server.request("GET", path)
    assert status == 200, (path, status)
    return json.loads(body)


def connect(root):
    return sqlite3.connect(f"file:{db_path(root)}?mode=ro", uri=True, isolation_level=None)


def spawn(script, root, args=()):
    process = subprocess.Popen(
        [sys.executable, "-I", "-c", script, str(db_path(root)), *args],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    assert process.stdout.readline().strip() == "ready", process.stderr.read()
    return process


def latency(args, work):
    """The time and the CPU time of the client and the server for each kind of read."""
    root = work / "latency"
    prepare(root, args.d3, args.base_time, args.port)
    server = start(args.d3, root, args.port)
    conn = connect(root)
    try:
        ids = [r[0] for r in conn.execute("SELECT program_id FROM programs")]
        services = [r[0] for r in conn.execute("SELECT DISTINCT service_id FROM programs")]
        at = sorted(p["startAt"] for p in get_json(server, "/api/programs"))[len(ids) // 2]

        def on_http(path, keep=None):
            def read():
                status, body = server.request("GET", path)
                assert status == 200
                if keep is None:
                    return 1
                return sum(1 for p in json.loads(body) if keep(p))
            return read

        def on_sql(sql, params, parse=False):
            def read():
                rows = conn.execute(sql, params).fetchall()
                if parse:
                    return len([json.loads(r[0]) for r in rows])
                return len(",".join(r[0] for r in rows)) and 1
            return read

        start_at = "json_extract(api, '$.startAt')"
        cases = {
            "by_id": (200, [
                on_http(f"/api/programs/{i}") for i in ids[::97]], [
                on_sql("SELECT api FROM programs WHERE program_id = ?", (i,)) for i in ids[::97]]),
            "by_service": (60, [
                on_http(f"/api/services/{s}/programs") for s in services], [
                on_sql("SELECT api FROM programs WHERE service_id = ? ORDER BY seq", (s,))
                for s in services]),
            "all": (20, [on_http("/api/programs")], [on_sql("SELECT api FROM programs", ())]),
            "range_6h": (10, [
                on_http("/api/programs", lambda p: at <= p["startAt"] < at + 6 * HOUR)], [
                on_sql(f"SELECT api FROM programs WHERE {start_at} >= ? AND {start_at} < ?",
                       (at, at + 6 * HOUR), parse=True)]),
            "title": (10, [
                on_http("/api/programs", lambda p: "討論" in (p.get("name") or ""))], [
                on_sql("SELECT api FROM programs WHERE json_extract(api, '$.name') LIKE ?",
                       ("%討論%",), parse=True)]),
        }
        for name, (count, http, sql) in cases.items():
            for round_no in range(3):
                for method, reads in (("http", http), ("sql", sql)):
                    times, found = [], 0
                    server_cpu = api.cpu_ns(server.pid)
                    client_cpu = time.process_time_ns()
                    for n in range(count):
                        begin = time.perf_counter()
                        found = reads[n % len(reads)]()
                        times.append((time.perf_counter() - begin) * 1000)
                    client_cpu = (time.process_time_ns() - client_cpu) / 1e6 / count
                    server_cpu = (api.cpu_ns(server.pid) - server_cpu) / 1e6 / count
                    emit("latency", query=name, method=method, round=round_no, found=found,
                         median_ms=round(statistics.median(times), 3),
                         client_cpu_ms=round(client_cpu, 3), server_cpu_ms=round(server_cpu, 3))
        # A view doesn't add anything to the plan.
        copy = sqlite3.connect(":memory:")
        conn.backup(copy)
        copy.execute("CREATE VIEW public_programs_v1 AS "
                     "SELECT program_id, service_id, seq, api AS program FROM programs")
        for label, sql in (
                ("table", "SELECT api FROM programs WHERE program_id = ?"),
                ("view", "SELECT program FROM public_programs_v1 WHERE program_id = ?")):
            emit("view", config=label, plan=[
                r[3] for r in copy.execute("EXPLAIN QUERY PLAN " + sql, (ids[0],))])
        # The same programs as the API, after the start.
        same = {r[0] for r in conn.execute("SELECT api FROM programs")}
        same = {json.dumps(json.loads(p), sort_keys=True) for p in same}
        served = {json.dumps(p, sort_keys=True) for p in get_json(server, "/api/programs")}
        emit("freshness", only_db=len(same - served), only_api=len(served - same),
             programs=len(served))
    finally:
        conn.close()
        server.stop()


def permission(args, work):
    """Reads as `nobody`, which can't write to the database nor to its directory."""
    root = work / "permission"
    prepare(root, args.d3, args.base_time, args.port)
    for path in (work, root, root / "cache"):
        path.chmod(0o755)

    def read(label):
        script = ("import sqlite3, sys\n"
                  "try:\n"
                  "    c = sqlite3.connect('file:%s?' % sys.argv[1] + sys.argv[2], uri=True)\n"
                  "    print('ok', c.execute('SELECT COUNT(*) FROM programs').fetchone()[0])\n"
                  "except sqlite3.Error as e:\n"
                  "    print('error', e)\n")
        for query in ("mode=ro", "mode=ro&immutable=1"):
            done = subprocess.run(
                [*NOBODY, sys.executable, "-I", "-c", script, str(db_path(root)), query],
                capture_output=True, text=True, check=True)
            emit("permission", server=label, uri=query, result=done.stdout.strip(),
                 files={n: oct((root / "cache" / n).stat().st_mode & 0o777) for n in files(root)})

    server = start(args.d3, root, args.port)
    try:
        read("running")
    finally:
        server.stop()
    read("stopped")


def collections(args, work, label, journal_mode, reader, count=1):
    """Collections for a while, with external readers, and then without them."""
    root = work / f"readers-{label}-{journal_mode}"
    prepare(root, args.d3, args.base_time, args.port)
    settings(root, journal_mode, "*/4 * * * * * *")
    flag = root / "use-updated-eit"
    server = start(args.d3, root, args.port)
    readers = []
    try:
        ids = [p["id"] for p in get_json(server, "/api/programs")]
        before = len(run_log(server).splitlines())
        result = {"wal_start": wal_bytes(root)}

        def phase(seconds):
            latencies, not_ok, peak = [], 0, 0
            begin = toggled = time.monotonic()
            n = 0
            while time.monotonic() - begin < seconds:
                if time.monotonic() - toggled >= 4:
                    toggled = time.monotonic()
                    flag.unlink() if flag.exists() else flag.touch()
                t0 = time.perf_counter()
                status = request_status(args.port, f"/api/programs/{ids[n * 97 % len(ids)]}")
                latencies.append((time.perf_counter() - t0) * 1e6)
                not_ok += status != 200
                peak = max(peak, wal_bytes(root))
                n += 1
            return latencies, not_ok, peak

        if reader == "http":
            # The same load through the API, for comparison with "loop8".
            readers = [spawn(HTTP_LOOP, root, args=[str(args.port)]) for _ in range(count)]
        elif reader:
            script = HOLD if reader == "hold" else LOOP
            readers = [spawn(script, root) for _ in range(count)]
        latencies, not_ok, peak = phase(args.seconds)
        log = run_log(server).splitlines()[before:]
        result.update(
            collect_ms=times_of(log), errors=sum(" ERROR " in l for l in log),
            warnings=sum(" WARN " in l for l in log), not_ok=not_ok,
            p50_us=round(run.percentile(latencies, 50)), p99_us=round(run.percentile(latencies, 99)),
            max_us=round(max(latencies)), wal_peak=peak)
        for process in readers:
            if reader in ("loop", "http"):
                process.terminate()
                reads, errors = process.communicate()[0].split()
                result["reader_reads"] = result.get("reader_reads", 0) + int(reads)
                result["reader_errors"] = result.get("reader_errors", 0) + int(errors)
            else:
                process.kill()
                process.wait()
        readers = []  # "hold" has been killed in the middle of its transaction.
        result["error_samples"] = sorted({
            l.split(" ERROR ", 1)[1][:200] for l in log if " ERROR " in l})[:5]
        before = len(run_log(server).splitlines())
        latencies, not_ok, peak = phase(args.seconds)
        log = run_log(server).splitlines()[before:]
        result.update(after_wal_peak=peak, after_wal_end=wal_bytes(root),
                      after_errors=sum(" ERROR " in l for l in log), after_not_ok=not_ok,
                      after_collect_ms=times_of(log))
        checkpoint = connect(root)
        result["integrity"] = checkpoint.execute("PRAGMA quick_check").fetchone()[0]
        checkpoint.close()
        emit("readers", reader=label, journal_mode=journal_mode, **result)
    finally:
        for process in readers:
            process.kill()
            process.wait()
        server.stop()
        flag.unlink(missing_ok=True)


def request_status(port, path, timeout=60):
    """The status of a response, or 0 when none comes in time."""
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=timeout)
    try:
        conn.request("GET", path)
        response = conn.getresponse()
        response.read()
        return response.status
    except OSError:
        return 0
    finally:
        conn.close()


def run_log(server):
    import re
    return re.sub(r"\x1b\[[0-9;]*m", "", server.log_path.read_text(errors="replace"))


def times_of(lines):
    import re
    units = {"s": 1000, "ms": 1, "us": 0.001, "µs": 0.001, "ns": 0.000001, "m": 60000}
    return [round(sum(int(v) * units[u] for v, u in re.findall(
                r"([0-9]+)(ms|us|µs|ns|s|m)", line.split("elapsed=", 1)[1])), 1)
            for line in lines
            if "Done" in line and 'job="update-schedules"' in line and "elapsed=" in line]


def readers(args, work):
    for journal_mode in args.journal_modes.split(","):
        for label, reader, count in (("none", None, 0), ("hold", "hold", 1),
                                     ("loop8", "loop", 8), ("http8", "http", 8)):
            if args.readers and label not in args.readers.split(","):
                continue
            collections(args, work, label, journal_mode, reader, count)
            shutil.rmtree(work / f"readers-{label}-{journal_mode}")


def snapshot(args, work):
    """Copies of the database made by another process, while idle and during collections."""
    root = work / "snapshot"
    prepare(root, args.d3, args.base_time, args.port)
    settings(root, "wal", "*/4 * * * * * *")
    flag = root / "use-updated-eit"
    server = start(args.d3, root, args.port)
    stop = threading.Event()

    def toggle():
        while not stop.wait(4):
            flag.unlink() if flag.exists() else flag.touch()

    try:
        for phase in ("unchanged", "changing"):
            if phase == "changing":
                thread = threading.Thread(target=toggle)
                thread.start()
            before = len(run_log(server).splitlines())
            for method in ("backup_all", "backup_steps", "vacuum_into"):
                for round_no in range(5):
                    copy = work / "copy.sqlite3"
                    copy.unlink(missing_ok=True)
                    source = connect(root)
                    cpu, begin = time.process_time(), time.perf_counter()
                    if method == "vacuum_into":
                        source.execute("VACUUM INTO ?", (str(copy),))
                    else:
                        target = sqlite3.connect(copy)
                        if method == "backup_all":
                            source.backup(target)
                        else:
                            source.backup(target, pages=256, sleep=0.01)
                        target.close()
                    elapsed, cpu = time.perf_counter() - begin, time.process_time() - cpu
                    source.close()
                    check = sqlite3.connect(copy)
                    programs = check.execute("SELECT COUNT(*) FROM programs").fetchone()[0]
                    check.close()
                    emit("snapshot", phase=phase, method=method, round=round_no,
                         ms=round(elapsed * 1000), cpu_ms=round(cpu * 1000),
                         bytes=copy.stat().st_size, programs=programs, wal=wal_bytes(root))
                    time.sleep(1.3)
            log = run_log(server).splitlines()[before:]
            emit("snapshot_server", phase=phase, collect_ms=times_of(log),
                 errors=sum(" ERROR " in l for l in log))
    finally:
        stop.set()
        server.stop()


def migration(args, work):
    """A newer mirakc rebuilds the table while another process reads it."""
    for label, binary in (("generated", args.generated), ("no-api", args.noapi)):
        root = work / f"migration-{label}"
        prepare(root, args.d3, args.base_time, args.port)
        conn = connect(root)

        def read(sql):
            try:
                return conn.execute(sql).fetchone()[0]
            except sqlite3.Error as error:
                return f"error: {error}"

        conn.execute("BEGIN")
        before = read("SELECT COUNT(*) FROM programs")
        begin = time.monotonic()
        server = start(binary, root, args.port)
        try:
            started = round(time.monotonic() - begin, 2)
            held = read("SELECT COUNT(api) FROM programs")
            conn.execute("COMMIT")
            emit("migration", newer=label, before=before, start_s=started, held_transaction=held,
                 new_transaction=read("SELECT COUNT(api) FROM programs"),
                 user_version=read("PRAGMA user_version"),
                 errors=sum(" ERROR " in l for l in run_log(server).splitlines()))
        finally:
            conn.close()
            server.stop()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("d3", type=Path)
    parser.add_argument("generated", type=Path)
    parser.add_argument("noapi", type=Path)
    parser.add_argument("--scenarios", default="latency,permission,readers,snapshot,migration")
    parser.add_argument("--journal-modes", default="wal,delete")
    parser.add_argument("--readers", help="e.g. none,hold")
    parser.add_argument("--seconds", type=int, default=24)
    parser.add_argument("--port", type=int, default=41200)
    args = parser.parse_args()
    for name in ("d3", "generated", "noapi"):
        setattr(args, name, str(getattr(args, name).resolve()))
    args.base_time = run.current_minute()
    with tempfile.TemporaryDirectory(prefix="mirakc-119-") as work:
        Path(work).chmod(0o755)
        for name in args.scenarios.split(","):
            globals()[name](args, Path(work))
    emit("environment", sqlite=sqlite3.sqlite_version)


if __name__ == "__main__":
    main()
