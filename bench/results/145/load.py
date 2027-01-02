#!/usr/bin/env python3
"""Open-loop load on the programs API of D11a, with the time of the queue of the worker (#145).

    load.py <mirakc> <importer> <config>

<mirakc> is built from `feat/issue-145-measure`.  <importer> is D3, which imports schedules.json
into the database of the EPG.  <config> is `one`, `rw` or `d3` (1, 2 or 4 connections), with
`+noapi` (no derived column) or `+delete` (rollback journal).  One JSON object is written to the
standard output.  Linux only.
"""

import argparse
import asyncio
import json
import multiprocessing
import os
import random
import re
import shlex
import signal
import sys
import tempfile
import threading
import time
from datetime import datetime
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")]

import generate  # noqa: E402
import run  # noqa: E402

PORT = 40773
PHASES = [("warmup", 1, 10), ("normal", 1, 30), ("busy", 8, 30), ("peak", 32, 30),
          ("overload", 64, 30), ("recovery", 1, 30)]
RATES = {"program_by_id": 20.0, "programs_by_service": 10.0, "programs_all": 0.2}
TIMEOUT = 10.0


# load generator


class Pool:
    def __init__(self):
        self.idle = []

    async def request(self, method, path, body=b""):
        conn = self.idle.pop() if self.idle else None
        if conn is None:
            conn = await asyncio.open_connection("127.0.0.1", PORT)
        reader, writer = conn
        try:
            head = f"{method} {path} HTTP/1.1\r\nhost: localhost\r\n"
            if body:
                head += f"content-type: application/json\r\ncontent-length: {len(body)}\r\n"
            writer.write(head.encode() + b"\r\n" + body)
            headers = (await reader.readuntil(b"\r\n\r\n")).lower()
            status = int(headers.split(None, 2)[1])
            length = re.search(rb"content-length: *(\d+)", headers)
            if length:
                await reader.readexactly(int(length[1]))
            elif b"transfer-encoding: chunked" in headers:
                while size := int(await reader.readuntil(b"\r\n"), 16):
                    await reader.readexactly(size + 2)
                await reader.readexactly(2)
            else:
                await reader.read()
        except BaseException:
            writer.close()
            raise
        # mirakc closes the connection after each response.
        if b"connection: close" in headers:
            writer.close()
        else:
            self.idle.append(conn)
        return status


def arrivals(kind, start, seed):
    """Poisson arrivals: (the scheduled time, the phase, seconds since the phase began)."""
    rng = random.Random(f"{seed}:{kind}")
    begin = start
    for phase, factor, seconds in PHASES:
        rate = RATES[kind] * (factor if kind in RATES else 1)
        at = begin + rng.expovariate(rate)
        while at < begin + seconds:
            yield at, phase, at - begin
            at += rng.expovariate(rate)
        begin += seconds


async def drive(kind, start, paths, out, seed):
    pool = Pool()
    rng = random.Random(f"{seed}:{kind}:path")
    limit = asyncio.Semaphore(512)
    tasks = set()

    async def one(at, phase, offset, lag):
        method, path, body = paths(rng)
        status = None
        try:
            async with asyncio.timeout(at + TIMEOUT - time.time()):
                async with limit:
                    status = await pool.request(method, path, body)
                    if method == "POST" and status == 201:
                        program_id = json.loads(body)["programId"]
                        status = await pool.request(
                            "DELETE", f"/api/recording/schedules/{program_id}")
        except TimeoutError:
            status = "timeout"
        except (OSError, asyncio.IncompleteReadError) as err:
            status = type(err).__name__
        out.append((phase, offset, (time.time() - at) * 1000, lag, status))

    for at, phase, offset in arrivals(kind, start, seed):
        delay = at - time.time()
        if delay > 0:
            await asyncio.sleep(delay)
        task = asyncio.create_task(one(at, phase, offset, (time.time() - at) * 1000))
        tasks.add(task)
        task.add_done_callback(tasks.discard)
    while tasks:
        await asyncio.wait(tasks)


def generator(kind, start, ids, out_path, seed):
    def paths(rng):
        if kind == "program_by_id":
            return "GET", f"/api/programs/{rng.choice(ids['programs'])}", b""
        if kind == "programs_by_service":
            return "GET", f"/api/services/{rng.choice(ids['services'])}/programs", b""
        if kind == "programs_all":
            return "GET", "/api/programs", b""
        program_id = rng.choice(ids["spare"])
        body = {"programId": program_id, "options": {"contentPath": f"w/{program_id}.m2ts"}}
        return "POST", "/api/recording/schedules", json.dumps(body).encode()

    out = []
    asyncio.run(drive(kind, start, paths, out, seed))
    cpu = os.times()
    Path(out_path).write_text(json.dumps({"requests": out, "cpu_s": cpu.user + cpu.system}))


# server


def prepare(work, importer, journal_mode):
    root = work / "fixture"
    argv = ["--out", str(root), "--base-time", str(int(time.time() // 60 * 60 * 1000)),
            "--port", str(PORT), "--records", "1000", "--schedules", "100", "--epg-cache"]
    expected = generate.generate(generate.parse_args(argv))["expected"]
    config = json.loads((root / "config.yml").read_text())
    config["epg"]["sqlite"] = {"journal-mode": journal_mode, "synchronous": "normal"}
    config["jobs"]["update-schedules"]["schedule"] = "*/10 * * * * * *"
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    os.environ["MIRAKC_EPG_DB_ARCH"] = "d3"
    run.import_fixture(
        argparse.Namespace(binary=importer, port=PORT, timeout=120), root, expected)
    return root, expected


def percentiles(values):
    if not values:
        return None
    values = sorted(values)
    pick = lambda q: round(values[min(len(values) - 1, int(q * len(values)))], 2)  # noqa: E731
    return {"n": len(values), "p50": pick(0.5), "p99": pick(0.99), "max": round(values[-1], 2)}


def phase_of(at, start):
    for phase, _, seconds in PHASES:
        if at < start + seconds:
            return phase if at >= start else None
        start += seconds


def queue_metrics(log, start):
    pattern = re.compile(
        r'^(\S+) TRACE sqlite_queue: wait_us=(\d+) run_us=(\d+) depth=(\d+) thread="?(?:Some\(")?'
        r'([\w-]+)')
    rows = {}
    for line in log.splitlines():
        m = pattern.match(line)
        if not m:
            continue
        phase = phase_of(datetime.fromisoformat(m[1]).timestamp(), start)
        if phase:
            row = rows.setdefault((phase, m[5]), ([], [], []))
            for i in range(3):
                row[i].append(int(m[i + 2]))
    return [{"phase": phase, "thread": thread,
             "wait_ms": percentiles([v / 1000 for v in wait]),
             "run_ms": percentiles([v / 1000 for v in runs]),
             "depth_max": max(depth)}
            for (phase, thread), (wait, runs, depth) in sorted(rows.items())]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mirakc")
    parser.add_argument("importer")
    parser.add_argument("config")
    parser.add_argument("--seed", type=int, default=1)
    args = parser.parse_args()
    arch, *flags = args.config.split("+")

    work = Path(tempfile.mkdtemp(prefix="mirakc-145-"))
    root, expected = prepare(work, str(Path(args.importer).resolve()),
                             "delete" if "delete" in flags else "wal")
    os.environ["MIRAKC_EPG_DB_ARCH"] = arch
    os.environ["RUST_LOG"] = "info,sqlite_queue=trace"
    if "noapi" in flags:
        os.environ["MIRAKC_EPG_NO_API"] = "1"
    server = run.Server(argparse.Namespace(
        binary=str(Path(args.mirakc).resolve()), memory_limit=None, epg_fresh=True), root, PORT)
    samples = []
    done = threading.Event()

    def sample():
        while not done.wait(0.5):
            stats = run.process_stats(server.pid)
            anon = re.search(r"^Anonymous:\s*(\d+)",
                             run.read_text(f"/proc/{server.pid}/smaps_rollup") or "", re.M)
            if anon:
                samples.append((time.time(), int(anon[1]) / 1024, stats.get("cpu_ms", 0)))
        
    try:
        run.wait_ready(server, expected, 120)
        get = lambda path: json.loads(server.request("GET", path)[1])  # noqa: E731
        programs = get("/api/programs")
        scheduled = {s["program"]["id"] for s in get("/api/recording/schedules")}
        soon = time.time() * 1000 + 3 * 3600e3
        ids = {
            "programs": [p["id"] for p in programs],
            "services": [s["id"] for s in get("/api/services")],
            "spare": [p["id"] for p in programs
                      if p["startAt"] > soon and p["id"] not in scheduled][:200],
        }
        size = len(server.request("GET", "/api/programs")[1])

        start = time.time() + 3
        kinds = [*RATES, "schedule"]
        RATES_ALL = {**RATES, "schedule": 1.0}
        processes = []
        for kind in kinds:
            p = multiprocessing.Process(
                target=start_generator,
                args=(kind, start, ids, str(work / f"{kind}.json"), args.seed, RATES_ALL))
            p.start()
            processes.append(p)
        sampler = threading.Thread(target=sample, daemon=True)
        sampler.start()
        flag = root / "use-updated-eit"
        end = start + sum(seconds for _, _, seconds in PHASES)
        while time.time() < end:
            time.sleep(10)
            flag.unlink() if flag.exists() else flag.touch()
        for p in processes:
            p.join()

        # Stopped in the middle of an overload.
        again = multiprocessing.Process(target=shutdown_load, args=(ids,), daemon=True)
        again.start()
        time.sleep(5)
        done.set()
        sampler.join()
        stopping = time.monotonic()
        server.conn = None
        clean, _ = server.stop()
        stop_s = time.monotonic() - stopping
        again.kill()
        again.join()

        log = re.sub(r"\x1b\[[0-9;]*m", "", server.log_path.read_text(errors="replace"))
        result = {"config": args.config, "programs_all_bytes": size, "api": {},
                  "generator_cpu_s": 0, "shutdown": {"clean": clean, "seconds": round(stop_s, 2),
                                                     "returncode": server.process.returncode}}
        for kind in kinds:
            data = json.loads((work / f"{kind}.json").read_text())
            result["generator_cpu_s"] += data["cpu_s"]
            for phase, _, _ in PHASES[1:]:
                rows = [r for r in data["requests"] if r[0] == phase
                        and (phase != "recovery" or r[1] >= 10)]
                ok = (200, 404) if kind == "program_by_id" else (200,)
                bad = [r[4] for r in rows if r[4] not in ok]
                result["api"].setdefault(phase, {})[kind] = {
                    "latency_ms": percentiles([r[2] for r in rows]),
                    "send_lag_ms_p99": (percentiles([r[3] for r in rows]) or {}).get("p99"),
                    "failed": len(bad),
                    "failed_statuses": sorted({str(s) for s in bad}),
                }
        result["queue"] = queue_metrics(log, start)
        memory = {}
        previous = None
        for at, anon, cpu in samples:
            phase = phase_of(at, start)
            if phase:
                row = memory.setdefault(phase, {"anon_mib_max": 0, "cpu_ms": 0})
                row["anon_mib_max"] = max(row["anon_mib_max"], round(anon))
                if previous is not None:
                    row["cpu_ms"] += cpu - previous
            previous = cpu
        result["server"] = memory
        result["collections_ms"] = [
            round(sum(float(n) * {"s": 1000, "ms": 1, "us": 0.001, "m": 60000}[u]
                      for n, u in re.findall(r"(\d+)(ms|us|m|s)", e)))
            for e in re.findall(r'Done job="update-schedules" elapsed=([^\n]*)', log)]
        result["panics"] = log.count("panicked")
        result["errors"] = re.findall(r" ERROR ([^\n]{0,200})", log)[:5]
        print(json.dumps(result))
    finally:
        done.set()
        if server.process.poll() is None:
            os.killpg(server.pid, signal.SIGKILL)
        import shutil
        shutil.rmtree(work, ignore_errors=True)


def start_generator(kind, start, ids, out_path, seed, rates):
    RATES.update(rates)
    if kind == "schedule":
        # The rate of the writes of schedules does not change.
        RATES[kind] = rates[kind]
        PHASES[:] = [(name, 1, seconds) for name, _, seconds in PHASES]
    generator(kind, start, ids, out_path, seed)


def shutdown_load(ids):
    async def load():
        pool = Pool()
        while True:
            path = f"/api/services/{random.choice(ids['services'])}/programs"

            async def one():
                try:
                    await pool.request("GET", path)
                except (OSError, asyncio.IncompleteReadError):
                    pass

            asyncio.ensure_future(one())
            await asyncio.sleep(1 / 640)

    asyncio.run(load())


if __name__ == "__main__":
    main()
