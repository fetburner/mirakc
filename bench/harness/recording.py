#!/usr/bin/env python3
"""Records while the API, live streaming, EPG updates and record removal are running (issue #23).

The integrity of the recorded files is judged separately from the performance figures.  See
bench/README.md.
"""

import argparse
import hashlib
import http.client
import json
import random
import shlex
import shutil
import sys
import tempfile
import threading
import time
from datetime import datetime, timezone
from pathlib import Path

import run
import ts

HARNESS = Path(__file__).resolve().parent


class Client:
    """A keep-alive connection for one thread."""

    def __init__(self, port):
        self.port = port
        self.conn = None

    def request(self, method, path, body=None):
        if self.conn is None:
            self.conn = http.client.HTTPConnection("127.0.0.1", self.port, timeout=60)
        headers = {}
        if body is not None:
            body = json.dumps(body)
            headers["Content-Type"] = "application/json"
        try:
            self.conn.request(method, path, body=body, headers=headers)
            response = self.conn.getresponse()
            return response.status, response.read()
        except (OSError, http.client.HTTPException):
            self.conn.close()
            self.conn = None
            raise

    def get_json(self, path):
        status, body = self.request("GET", path)
        if status != 200:
            raise RuntimeError(f"GET {path}: {status}")
        return json.loads(body)


def prepare(args, root):
    """The fixture of #21 with paced tuners, pass-through filters and frequent EPG updates."""
    expected = run.prepare(args, root)
    config = json.loads((root / "config.yml").read_text())
    command = " ".join(
        [
            shlex.quote(sys.executable),
            shlex.quote(str(HARNESS / "paced_tuner.py")),
            f"--rate={args.rate}",
            f"--drop-every={args.drop_every}",
        ]
    )
    config["tuners"] = [
        {"name": f"paced-{n}", "types": ["GR", "BS", "CS"], "command": command, "decoded": True}
        for n in range(args.concurrent + args.streams + 2)
    ]
    config["filters"] = {
        "program-filter": {"command": "cat"},
        "service-filter": {"command": "cat"},
    }
    if args.epg_update_secs:
        config["jobs"]["update-schedules"]["schedule"] = f"*/{args.epg_update_secs} * * * * * *"
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    return expected


class Load:
    """Background load which runs while recordings are made."""

    def __init__(self, args, root, results, run_index):
        self.args = args
        self.root = root
        self.results = results
        self.run_index = run_index
        self.stop = threading.Event()
        self.phase = "before recording"
        self.lock = threading.Lock()
        self.threads = []
        self.stream_checkers = []
        self.errors = []

    def add(self, scenario, metric, value, unit, trial=0):
        with self.lock:
            self.results.add(scenario, metric, value, unit, self.run_index, trial)

    def start(self, function, *arguments):
        def guarded():
            try:
                function(*arguments)
            except Exception as err:  # reported as a failure of the run
                if not self.stop.is_set():
                    self.errors.append(f"{function.__name__}: {err!r}")

        thread = threading.Thread(target=guarded, daemon=True)
        thread.start()
        self.threads.append(thread)

    def api(self):
        client = Client(self.args.port)
        rng = random.Random(f"{self.args.seed}:api")
        services = [s["id"] for s in client.get_json("/api/services")]
        trial = 0
        record_ids = []
        while not self.stop.is_set():
            path = "/api/recording/records"
            for name in ("records_list", "record_by_id", "programs_by_service"):
                if name == "record_by_id":
                    if not record_ids:
                        continue
                    path = f"/api/recording/records/{rng.choice(record_ids)}"
                elif name == "programs_by_service":
                    path = f"/api/services/{rng.choice(services)}/programs"
                started = time.perf_counter()
                status, body = client.request("GET", path)
                latency = (time.perf_counter() - started) * 1000
                # A record may be removed between the list and the request for it.
                if status == 200:
                    self.add(f"{name} ({self.phase})", "latency", latency, "ms", trial)
                    if name == "records_list":
                        record_ids = [r["id"] for r in json.loads(body)]
                elif not (name == "record_by_id" and status == 404):
                    self.errors.append(f"GET {path}: {status}")
            trial += 1
            self.stop.wait(self.args.api_interval)

    def live_stream(self, channel):
        checker = ts.Checker()
        self.stream_checkers.append(checker)
        conn = http.client.HTTPConnection("127.0.0.1", self.args.port, timeout=30)
        try:
            conn.request("GET", f"/api/channels/{channel['type']}/{channel['channel']}/stream")
            response = conn.getresponse()
            if response.status != 200:
                raise RuntimeError(f"stream: {response.status}")
            while not self.stop.is_set():
                data = response.read1(65536)
                if not data:
                    raise RuntimeError("the stream ended")
                checker.feed(data)
        finally:
            conn.close()

    def update_epg(self):
        """Makes the next collection see changed EIT sections, alternately."""
        flag = self.root / "use-updated-eit"
        while not self.stop.wait(self.args.epg_update_secs):
            if flag.exists():
                flag.unlink()
            else:
                flag.touch()

    def write_schedules(self, program_ids):
        """Adds and removes schedules, so that the database is written and checkpointed."""
        client = Client(self.args.port)
        trial = 0
        while not self.stop.wait(self.args.write_interval):
            program_id = program_ids[trial % len(program_ids)]
            started = time.perf_counter()
            status, _ = client.request("POST", "/api/recording/schedules", {
                "programId": program_id,
                "options": {"contentPath": f"writes/{program_id}.m2ts"},
            })
            latency = (time.perf_counter() - started) * 1000
            # An EPG update may have removed the program.
            if status == 404:
                trial += 1
                continue
            if status != 201:
                raise RuntimeError(f"POST a schedule: {status}")
            self.add(f"schedule_add ({self.phase})", "latency", latency, "ms", trial)
            status, _ = client.request("DELETE", f"/api/recording/schedules/{program_id}")
            if status != 200:
                raise RuntimeError(f"DELETE a schedule: {status}")
            trial += 1

    def count_checkpoints(self):
        """In the WAL mode, the database file is modified only by checkpoints."""
        database = self.root / "recording" / "mirakc.sqlite3"
        modified = database.stat().st_mtime_ns
        count = 0
        while not self.stop.wait(0.05):
            current = database.stat().st_mtime_ns
            if current != modified:
                modified = current
                count += 1
        self.add("whole_run", "database_file_updates", count, "count")

    def remove_records(self, record_ids):
        client = Client(self.args.port)
        for trial, record_id in enumerate(record_ids):
            started = time.perf_counter()
            status, _ = client.request("DELETE", f"/api/recording/records/{record_id}?purge=true")
            latency = (time.perf_counter() - started) * 1000
            if status == 200:
                self.add(f"record_delete ({self.phase})", "latency", latency, "ms", trial)
            else:
                self.errors.append(f"DELETE record: {status}")
            if self.stop.wait(self.args.api_interval):
                break

    def join(self):
        self.stop.set()
        for thread in self.threads:
            thread.join(timeout=60)


def spare_programs(client, cycles):
    """Programs far in the future which are neither scheduled nor going to be recorded."""
    scheduled = {s["program"]["id"] for s in client.get_json("/api/recording/schedules")}
    used = scheduled.union(*cycles)
    soon = time.time() * 1000 + 3 * 3_600_000
    spare = [
        p["id"]
        for p in client.get_json("/api/programs")
        if p["startAt"] > soon and p["id"] not in used
    ]
    if not spare:
        raise RuntimeError("no program to write schedules of")
    return spare[:100]


def choose_programs(client, channels, concurrent, cycles):
    """One program without a schedule for each recording, on `concurrent` channels."""
    scheduled = {s["program"]["id"] for s in client.get_json("/api/recording/schedules")}
    soon = time.time() * 1000 + 3 * 3_600_000
    services = client.get_json("/api/services")
    picked = []
    for channel in channels[:concurrent]:
        # Mirakurun program IDs are the service ID followed by a 5 digit event ID.
        ids = {
            s["id"]
            for s in services
            if s["channel"]["type"] == channel["type"]
            and s["channel"]["channel"] == channel["channel"]
        }
        free = [
            p["id"]
            for p in client.get_json("/api/programs")
            if p["id"] // 100_000 in ids and p["startAt"] > soon and p["id"] not in scheduled
        ]
        if len(free) < cycles:
            raise RuntimeError(f"not enough programs on {channel['name']}")
        picked.append(free[:cycles])
    return [list(cycle) for cycle in zip(*picked)]


def wait_records(client, program_ids, check, timeout):
    """Waits until `check` holds for the record of every program.

    The list is requested only until all the records appear, because it is so slow with many
    records that it would disturb the load which is measured.
    """
    deadline = time.monotonic() + timeout
    ids = {}
    while True:
        if len(ids) < len(program_ids):
            for record in client.get_json("/api/recording/records"):
                if record["program"]["id"] in program_ids:
                    ids[record["program"]["id"]] = record["id"]
        records = {
            program_id: client.get_json(f"/api/recording/records/{record_id}")
            for program_id, record_id in ids.items()
        }
        if len(records) == len(program_ids) and all(check(r) for r in records.values()):
            return records
        if time.monotonic() > deadline:
            return records
        time.sleep(0.1)


def verify(path):
    checker = ts.Checker()
    digest = hashlib.sha256()
    with open(path, "rb") as f:
        while data := f.read(188 * 4096):
            checker.feed(data)
            digest.update(data)
    return checker, digest.hexdigest()


def record_cycle(args, client, root, programs, load, trial, failures):
    """Records the programs at the same time and verifies the content files."""
    load.phase = "recording"
    requested = {}
    for program_id in programs:
        requested[program_id] = time.time_ns()
        status, body = client.request(
            "POST", "/api/recording/recorders", {"programId": program_id, "options": {}}
        )
        load.add("recording", "start_request", (time.time_ns() - requested[program_id]) / 1e6,
                 "ms", trial)
        if status != 201:
            failures.append(f"start {program_id}: {status} {body[:200]!r}")
    time.sleep(args.duration)

    stopped = {}
    for program_id in programs:
        stopped[program_id] = time.time_ns()
        status, _ = client.request("DELETE", f"/api/recording/recorders/{program_id}")
        load.add("recording", "stop_request", (time.time_ns() - stopped[program_id]) / 1e6,
                 "ms", trial)
        if status != 200:
            failures.append(f"stop {program_id}: {status}")
    load.phase = "after stop"

    records = wait_records(
        client, programs, lambda r: r["recording"]["status"] != "recording", args.timeout
    )
    hashed = wait_records(
        client, programs, lambda r: r["content"].get("sha256") is not None, args.timeout
    )
    for program_id in programs:
        record = hashed.get(program_id) or records.get(program_id)
        if record is None:
            failures.append(f"no record of {program_id}")
            continue
        status = record["recording"]["status"]
        if status != "finished":
            failures.append(f"{record['id']}: {status}")
        checker, digest = verify(root / "recording" / record["content"]["path"])
        if not checker.packets:
            failures.append(f"{record['id']}: empty content")
            continue
        values = {
            "packets": (checker.packets, "packets"),
            "lost_packets": (checker.lost_packets, "packets"),
            "repeated_packets": (checker.repeated_packets, "packets"),
            "garbage_bytes": (checker.garbage_bytes, "bytes"),
            "truncated_bytes": (checker.truncated_bytes, "bytes"),
            "tuner_changes": (checker.tuner_changes, "count"),
            "start_delay": ((checker.first_time_ns - requested[program_id]) / 1e6, "ms"),
            # Negative if the data made just before the stop request is not in the file.
            "stop_delay": ((checker.last_time_ns - stopped[program_id]) / 1e6, "ms"),
        }
        for metric, (value, unit) in values.items():
            load.add("recording", metric, value, unit, trial)
        # A recording is stopped at any byte, so an incomplete packet at the end is not a loss.
        if checker.errors:
            failures.append(
                f"{record['id']}: lost={checker.lost_packets} repeated="
                f"{checker.repeated_packets} garbage={checker.garbage_bytes} "
                f"tuner_changes={checker.tuner_changes}"
            )
        tail_loss = -values["stop_delay"][0]
        if tail_loss > args.max_tail_loss_ms:
            failures.append(f"{record['id']}: the last {tail_loss:.0f} ms are missing")
        if record["content"].get("sha256") != digest:
            failures.append(f"{record['id']}: SHA-256 differs from the file or is missing")
    return [r["id"] for r in records.values()]


def recording_run(args, root, results, run_index):
    """Returns the failures of the integrity checks."""
    expected = prepare(args, root)
    server = run.Server(args, root, args.port)
    failures = []
    load = Load(args, root, results, run_index)
    try:
        run.wait_ready(server, expected, args.timeout)
        client = Client(args.port)
        config = json.loads((root / "config.yml").read_text())
        channels = config["channels"]
        cycles = choose_programs(client, channels, args.concurrent, args.cycles)
        old_records = [r["id"] for r in client.get_json("/api/recording/records")]
        random.Random(f"{args.seed}:remove").shuffle(old_records)

        if args.api_interval > 0:
            load.start(load.api)
        if args.write_interval > 0:
            load.start(load.write_schedules, spare_programs(client, cycles))
        if args.storage == "sqlite":
            load.start(load.count_checkpoints)
        for n in range(args.streams):
            # From the last channel, so that the viewers need their own tuners if possible.
            load.start(load.live_stream, channels[-1 - n % len(channels)])
        if args.epg_update_secs:
            load.start(load.update_epg)

        time.sleep(args.baseline_secs)

        finished = []
        for trial, programs in enumerate(cycles):
            if args.remove_per_cycle:
                # Records of the previous cycle and of the fixture, during this recording.
                targets = finished + old_records[: args.remove_per_cycle]
                old_records = old_records[args.remove_per_cycle :]
                load.start(load.remove_records, targets)
            finished = record_cycle(args, client, root, programs, load, trial, failures)
            current = server.cgroup.read().get("cgroup_current")
            if current is not None:
                load.add("recording", "cgroup_current", current, "bytes", trial)
        load.join()
        stats = run.process_stats(server.pid)
        for metric, unit in (("peak_rss", "bytes"), ("cpu_ms", "ms")):
            if metric in stats:
                results.add("whole_run", metric, stats[metric], unit, run_index)
    finally:
        load.join()
        clean, memory = server.stop()
    for metric, unit in (("cgroup_peak", "bytes"), ("oom_kills", "count")):
        if metric in memory:
            results.add("whole_run", metric, memory[metric], unit, run_index)
        else:
            results.missing("whole_run", metric, run_index, server.cgroup.error or "no file")
    for checker in load.stream_checkers:
        if not checker.packets:
            failures.append("a live stream received nothing")
        # The broadcaster drops chunks for a viewer which is too slow, so this is not a failure of
        # the recording.
        results.add("live_stream", "lost_packets", checker.lost_packets, "packets", run_index)
    failures += load.errors
    log = server.log_path.read_text(errors="replace")
    results.add("whole_run", "dropped_chunk_warnings", log.count("No space, drop chunks"),
                "lines", run_index)
    results.add("whole_run", "epg_updates", log.count('Done job="update-schedules"'),
                "count", run_index)
    return failures


SMOKE = dict(
    size="small", schedules=20, records=50, runs=1, cycles=2, concurrent=2, streams=1,
    duration=3.0, baseline_secs=2.0, epg_update_secs=2, remove_per_cycle=2,
)


def parse_args(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", required=True, help="path to a mirakc binary")
    parser.add_argument("--label", required=True, help="e.g. A, A-prime or B")
    parser.add_argument("--env-name", default="x86_64")
    parser.add_argument("--out", help="default: bench/results/adhoc/<time>-rec-<label>-<env>")
    parser.add_argument("--build-info")
    parser.add_argument("--smoke", action="store_true")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--base-time", type=int)
    parser.add_argument("--size", choices=["small", "full"], default="full")
    parser.add_argument("--schedules", type=int, default=100)
    parser.add_argument("--records", type=int, default=1000)
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--cycles", type=int, default=5, help="recordings after another per run")
    parser.add_argument("--concurrent", type=int, default=4, help="recordings at the same time")
    parser.add_argument("--duration", type=float, default=60.0, help="seconds of one recording")
    parser.add_argument(
        "--baseline-secs", type=float, default=30.0, help="load without recording, before the first"
    )
    parser.add_argument("--rate", type=int, default=2_000_000, help="TS bytes per second")
    parser.add_argument("--streams", type=int, default=2, help="live streaming clients")
    parser.add_argument("--api-interval", type=float, default=0.1, help="0: no API load")
    parser.add_argument("--epg-update-secs", type=int, default=10, help="0: no EPG update")
    parser.add_argument("--remove-per-cycle", type=int, default=10, help="old records removed")
    parser.add_argument(
        "--write-interval", type=float, default=0,
        help="add and remove a schedule every this seconds; 0: no write load",
    )
    parser.add_argument(
        "--drop-every", type=int, default=0,
        help="let the tuner drop packets, in order to check that the loss is detected",
    )
    parser.add_argument(
        "--max-tail-loss-ms", type=float, default=1000.0,
        help="fail if data made this long before the stop request is not in the file",
    )
    parser.add_argument("--memory-limit", type=run.parse_size, help="e.g. 256M")
    parser.add_argument("--timeout", type=float, default=60.0)
    parser.add_argument("--port", type=int, default=40772)
    parser.add_argument("--workdir")
    run.add_storage_arguments(parser)
    args = parser.parse_args(argv)
    if args.smoke:
        for key, value in SMOKE.items():
            if getattr(args, key) == parser.get_default(key):
                setattr(args, key, value)
    if args.base_time is None:
        args.base_time = int(time.time() // 60 * 60 * 1000)
    args.binary = str(Path(args.binary).resolve())
    args.epg_fresh = False
    args.cold = False
    return args


def main():
    args = parse_args()
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    default_out = HARNESS.parent / "results" / "adhoc" / f"{stamp}-rec-{args.label}-{args.env_name}"
    out = Path(args.out) if args.out else default_out
    out.mkdir(parents=True, exist_ok=True)
    workdir = Path(args.workdir or tempfile.gettempdir()).resolve()
    workdir = Path(tempfile.mkdtemp(prefix="mirakc-rec-", dir=workdir))
    root = workdir / "fixture"
    results = run.Results(out)
    failures = []
    try:
        env = run.environment(args, workdir)
        env["fixture"] = dict(
            seed=args.seed, base_time=args.base_time, size=args.size,
            schedules=args.schedules, records=args.records,
        )
        env["load"] = {
            key: getattr(args, key)
            for key in (
                "runs", "cycles", "concurrent", "duration", "baseline_secs", "rate", "streams", "api_interval",
                "write_interval",
                "epg_update_secs", "remove_per_cycle", "drop_every", "max_tail_loss_ms",
            )
        }
        (out / "env.json").write_text(json.dumps(env, indent=2) + "\n")
        for index in range(args.runs):
            failures += [f"run {index}: {f}" for f in recording_run(args, root, results, index)]
            print(f"run {index + 1}/{args.runs} done", file=sys.stderr)
        results.summarize(env)
        with open(out / "summary.md", "a") as f:
            f.write("\n## Recording integrity\n\n")
            if failures:
                f.write(f"FAIL ({len(failures)})\n\n")
                f.writelines(f"- {failure}\n" for failure in failures)
            else:
                f.write("PASS: every recording finished, and no packet is missing or extra.\n")
    except BaseException:
        log = workdir / "mirakc.log"
        if log.exists():
            shutil.copy(log, out / "mirakc-failed.log")
        raise
    finally:
        shutil.rmtree(workdir, ignore_errors=True)
    print(out)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
