#!/usr/bin/env python3
"""Black-box measurements of a mirakc binary (issue #22).

Only the command line, the config file and the Web API of mirakc are used, so that any build can be
measured in the same way.  Linux only, standard library only.  See bench/README.md.
"""

import argparse
import hashlib
import http.client
import json
import os
import random
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from collections import Counter, defaultdict
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "fixtures"))
import generate  # noqa: E402

CLOCK_TICK = os.sysconf("SC_CLK_TCK")
# `?` lets strace skip the calls which the architecture doesn't have, such as open() on aarch64.
TRACED = "openat,?open,?stat,?lstat,?newfstatat,statx,fsync,fdatasync,?rename,?renameat,renameat2"
WRITE_CALLS = "write,writev,pwrite64,pwritev,pwritev2"
PROCESS_CALLS = "execve,clone,clone3,?fork,?vfork"


def percentile(values, q):
    """Nearest-rank percentile."""
    ordered = sorted(values)
    rank = max(1, -(-len(ordered) * q // 100))
    return ordered[int(rank) - 1]


def median(values):
    ordered = sorted(values)
    n = len(ordered)
    return (ordered[(n - 1) // 2] + ordered[n // 2]) / 2


def read_text(path, default=None):
    try:
        return Path(path).read_text()
    except OSError:
        return default


def command_output(argv):
    try:
        return subprocess.run(argv, capture_output=True, text=True, timeout=30).stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        return None


# cgroup


class Cgroup:
    """A memory cgroup holding mirakc and its child processes.  cgroup v1 and v2."""

    def __init__(self, limit):
        self.path = None
        self.version = None
        self.error = None
        name = f"mirakc-bench-{os.getpid()}-{time.monotonic_ns()}"
        try:
            v2 = Path("/sys/fs/cgroup/cgroup.controllers")
            if v2.exists() and "memory" in v2.read_text().split():
                self.version = 2
                self.path = Path("/sys/fs/cgroup") / name
                self.path.mkdir()
                if limit:
                    (self.path / "memory.max").write_text(str(limit))
                    (self.path / "memory.swap.max").write_text("0")
                (self.path / "memory.current").read_text()
            else:
                self.version = 1
                self.path = Path("/sys/fs/cgroup/memory") / name
                self.path.mkdir()
                if limit:
                    (self.path / "memory.limit_in_bytes").write_text(str(limit))
                    swap = self.path / "memory.memsw.limit_in_bytes"
                    if swap.exists():
                        swap.write_text(str(limit))
        except OSError as err:
            self.error = str(err)
            self.close()

    def enter(self):
        """Called in the child process before exec."""
        if self.path:
            (self.path / "cgroup.procs").write_text(str(os.getpid()))

    def read(self):
        if not self.path:
            return {}
        if self.version == 2:
            current, peak, events = "memory.current", "memory.peak", "memory.events"
        else:
            current = "memory.usage_in_bytes"
            peak = "memory.max_usage_in_bytes"
            events = "memory.oom_control"
        values = {}
        for metric, name in (("cgroup_current", current), ("cgroup_peak", peak)):
            text = read_text(self.path / name)
            if text is not None:
                values[metric] = int(text)
        for line in (read_text(self.path / events) or "").splitlines():
            key, _, value = line.partition(" ")
            if key == "oom_kill":
                values["oom_kills"] = int(value)
        return values

    def close(self):
        if self.path and self.path.exists():
            for _ in range(50):
                try:
                    self.path.rmdir()
                    break
                except OSError:
                    time.sleep(0.1)
        self.path = None


# process


def process_stats(pid):
    """CPU time, memory and I/O of one process."""
    values = {}
    stat = read_text(f"/proc/{pid}/stat")
    if stat:
        fields = stat.rsplit(")", 1)[1].split()
        # utime, stime and those of the children that have been waited for.
        values["cpu_ms"] = sum(int(v) for v in fields[11:13]) * 1000 / CLOCK_TICK
        values["cpu_children_ms"] = sum(int(v) for v in fields[13:15]) * 1000 / CLOCK_TICK
    for line in (read_text(f"/proc/{pid}/smaps_rollup") or "").splitlines():
        key, _, rest = line.partition(":")
        if key in ("Rss", "Pss"):
            values[key.lower()] = int(rest.split()[0]) * 1024
    for line in (read_text(f"/proc/{pid}/status") or "").splitlines():
        if line.startswith("VmHWM:"):
            values["peak_rss"] = int(line.split()[1]) * 1024
    for line in (read_text(f"/proc/{pid}/io") or "").splitlines():
        key, _, rest = line.partition(":")
        if key == "wchar":
            values["logical_write_bytes"] = int(rest)
        elif key == "write_bytes":
            values["physical_write_bytes"] = int(rest)
    return values


class Server:
    def __init__(self, args, root, port, trace_log=None):
        self.cgroup = Cgroup(args.memory_limit)
        self.log_path = root.parent / "mirakc.log"
        self.port = port
        argv = [args.binary, "-c", str(root / "config.yml")]
        if trace_log:
            argv = [
                "strace", "-f", "-ttt", "-y", "-s", "0", "--seccomp-bpf",
                "-e", f"trace={TRACED},{WRITE_CALLS},{PROCESS_CALLS}", "-o", str(trace_log),
            ] + argv
        env = dict(os.environ, RUST_LOG=os.environ.get("RUST_LOG", "info"))
        env.pop("MIRAKC_EPG_FRESH_PERIOD", None)
        if args.epg_fresh:
            env["MIRAKC_EPG_FRESH_PERIOD"] = "1day"
        self.log = open(self.log_path, "wb")
        self.started = time.monotonic()
        self.process = subprocess.Popen(
            argv,
            env=env,
            stdout=self.log,
            stderr=subprocess.STDOUT,
            preexec_fn=self.cgroup.enter,
            start_new_session=True,
        )
        self.conn = None

    @property
    def pid(self):
        return self.process.pid

    def request(self, method, path, body=None, timeout=60):
        """Returns (status, body) over a keep-alive connection."""
        if self.conn is None:
            self.conn = http.client.HTTPConnection("127.0.0.1", self.port, timeout=timeout)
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

    def wait_until(self, check, timeout):
        """Returns milliseconds from the start until `check` becomes true."""
        while True:
            if self.process.poll() is not None:
                raise RuntimeError(f"mirakc exited with {self.process.returncode}")
            try:
                if check():
                    return (time.monotonic() - self.started) * 1000
            except (OSError, http.client.HTTPException):
                pass
            if time.monotonic() - self.started > timeout:
                raise TimeoutError("timed out")
            time.sleep(0.01)

    def stop(self):
        if self.conn:
            self.conn.close()
        clean = True
        if self.process.poll() is None:
            os.killpg(self.pid, signal.SIGTERM)
            try:
                self.process.wait(timeout=20)
            except subprocess.TimeoutExpired:
                clean = False
                os.killpg(self.pid, signal.SIGKILL)
                self.process.wait()
        memory = self.cgroup.read()
        self.cgroup.close()
        self.log.close()
        return clean, memory


def count_of(server, path):
    status, body = server.request("GET", path, timeout=30)
    return len(json.loads(body)) if status == 200 else None


def wait_ready(server, expected, timeout):
    """Returns (ms until the first response, ms until all the fixture data is served)."""
    http_ready = server.wait_until(
        lambda: server.request("GET", "/api/version", timeout=timeout)[0] == 200, timeout
    )
    server.wait_until(
        lambda: count_of(server, "/api/recording/schedules") == expected["schedules"]["active"]
        and count_of(server, "/api/recording/history") == expected["schedules"]["history"],
        timeout,
    )
    data_ready = server.wait_until(
        lambda: count_of(server, "/api/programs") >= expected["programs"], timeout
    )
    return http_ready, data_ready


# environment


def drop_caches():
    try:
        os.sync()
        Path("/proc/sys/vm/drop_caches").write_text("3")
        return True
    except OSError:
        return False


def filesystem(path):
    return command_output(["findmnt", "-n", "-o", "SOURCE,FSTYPE,OPTIONS", "-T", str(path)])


def environment(args, workdir):
    cpuinfo = read_text("/proc/cpuinfo", "")
    model = re.search(r"^(?:model name|Model)\s*:\s*(.*)$", cpuinfo, re.M)
    meminfo = re.search(r"^MemTotal:\s*(\d+) kB", read_text("/proc/meminfo", ""), re.M)
    os_release = re.search(r'^PRETTY_NAME="?([^"\n]*)', read_text("/etc/os-release", ""), re.M)
    rotational = {
        p.parent.parent.name: p.read_text().strip()
        for p in Path("/sys/block").glob("*/queue/rotational")
    }
    with open(args.binary, "rb") as f:
        digest = hashlib.file_digest(f, "sha256").hexdigest()
    return {
        "started_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "label": args.label,
        "env_name": args.env_name,
        "argv": sys.argv,
        "binary": {
            "version": command_output([args.binary, "--version"]),
            "sha256": digest,
            "size": os.path.getsize(args.binary),
        },
        "build": args.build_info,
        "cpu": model.group(1) if model else None,
        "cores": os.cpu_count(),
        "memory_bytes": int(meminfo.group(1)) * 1024 if meminfo else None,
        "kernel": command_output(["uname", "-srm"]),
        "os": os_release.group(1) if os_release else None,
        "filesystem": filesystem(workdir),
        "block_rotational": rotational,
        "virtualized": " hypervisor" in cpuinfo,
        "memory_limit": args.memory_limit,
        "epg_fresh": args.epg_fresh,
    }


def sqlite_compile_options(log):
    """Logged only with `RUST_LOG=info,mirakc_core::sqlite=debug`, otherwise None."""
    match = re.search(r"sqlite\.compile_options\S*?=(?:\x1b\[[0-9;]*m)*(\[.*?\])", read_text(log, ""))
    return match and re.findall(r'"([^"]*)"', match[1])


def sqlite_version(log):
    """The version that the binary logs at startup, or None for a binary without SQLite."""
    match = re.search(r"sqlite\.version\S*?=(?:\x1b\[[0-9;]*m)*([\d.]+)", read_text(log, ""))
    return match and match[1]


# recording of results


class Results:
    def __init__(self, out):
        self.out = out
        self.file = open(out / "trials.jsonl", "w")
        self.rows = []

    def add(self, scenario, metric, value, unit, run, trial=0, **extra):
        row = dict(
            scenario=scenario, metric=metric, value=value, unit=unit, run=run, trial=trial, **extra
        )
        self.rows.append(row)
        self.file.write(json.dumps(row) + "\n")
        self.file.flush()

    def missing(self, scenario, metric, run, reason):
        self.add(scenario, metric, None, None, run, reason=reason)

    def summarize(self, env):
        """Each run is reduced to one value per statistic, then runs are compared."""
        samples = defaultdict(list)
        units = {}
        missing = {}
        for row in self.rows:
            key = (row["scenario"], row["metric"])
            if row["value"] is None:
                missing[key] = row["reason"]
                continue
            samples[key, row["run"]].append(row["value"])
            units[key] = row["unit"]
        per_key = defaultdict(list)
        for (key, run), values in samples.items():
            if key[1] == "latency":
                for q in (50, 95, 99):
                    per_key[key[0], f"latency p{q}"].append(percentile(values, q))
                per_key[key[0], "latency max"].append(max(values))
            elif len(values) > 1:
                per_key[key[0], f"{key[1]} p50"].append(median(values))
                per_key[key[0], f"{key[1]} max"].append(max(values))
            else:
                per_key[key].append(values[0])

        lines = [
            f"# {env['label']} ({env['env_name']})",
            "",
            f"- binary: {env['binary']['version']}",
            f"- started at: {env['started_at']}",
            f"- memory limit: {env['memory_limit'] or 'none'}",
            "",
            "Median of the runs, with the smallest and the largest run.",
            "",
            "| scenario | metric | unit | median | min | max | runs |",
            "|----------|--------|------|--------|-----|-----|------|",
        ]
        for scenario, metric in sorted(per_key):
            values = per_key[scenario, metric]
            unit = units.get((scenario, metric.rsplit(" ", 1)[0])) or units.get((scenario, metric))
            cells = [f"{v:.3f}".rstrip("0").rstrip(".") for v in
                     (median(values), min(values), max(values))]
            lines.append(
                f"| {scenario} | {metric} | {unit} | " + " | ".join(cells) + f" | {len(values)} |"
            )
        if missing:
            lines += ["", "Not measured:", ""]
            lines += [f"- {s} / {m}: {reason}" for (s, m), reason in sorted(missing.items())]
        (self.out / "summary.md").write_text("\n".join(lines) + "\n")


# workload


def make_scenarios(server, root, rng):
    """(name, function doing one request and returning its status, expected status)."""

    def get_json(path):
        status, body = server.request("GET", path)
        if status != 200:
            raise RuntimeError(f"GET {path}: {status}")
        return json.loads(body)

    services = [s["id"] for s in get_json("/api/services")]
    programs = get_json("/api/programs")
    scheduled = {s["program"]["id"] for s in get_json("/api/recording/schedules")}
    soon = time.time() * 1000 + 3 * 3_600_000
    free = [p["id"] for p in programs if p["startAt"] > soon and p["id"] not in scheduled]
    program_ids = [p["id"] for p in programs]
    record_ids = [r["id"] for r in get_json("/api/recording/records")]
    rng.shuffle(free)
    added = []

    def get(path_of):
        return lambda: server.request("GET", path_of())[0]

    def add_schedule():
        program_id = free.pop()
        added.append(program_id)
        body = {
            "programId": program_id,
            "options": {"contentPath": f"bench/{program_id}.m2ts"},
            "tags": ["bench"],
        }
        return server.request("POST", "/api/recording/schedules", body)[0]

    def delete_schedule():
        return server.request("DELETE", f"/api/recording/schedules/{added.pop()}")[0]

    scenarios = [
        ("programs_all", get(lambda: "/api/programs"), 200),
        ("programs_by_service",
         get(lambda: f"/api/services/{rng.choice(services)}/programs"), 200),
        ("program_by_id", get(lambda: f"/api/programs/{rng.choice(program_ids)}"), 200),
        ("schedules_list", get(lambda: "/api/recording/schedules"), 200),
        ("schedule_add", add_schedule, 201),
        ("schedule_delete", delete_schedule, 200),
        ("records_list", get(lambda: "/api/recording/records"), 200),
    ]
    if record_ids:
        scenarios.append(
            ("record_by_id",
             get(lambda: f"/api/recording/records/{rng.choice(record_ids)}"), 200)
        )
    return scenarios, {"free": free, "added": added}


def run_scenarios(args, server, root, results, run, windows=None):
    rng = random.Random(f"{args.seed}:requests")
    scenarios, state = make_scenarios(server, root, rng)
    num_added = 0
    for name, request, expected_status in scenarios:
        warmup, count = args.warmup, args.requests
        if name == "schedule_add":
            count = min(count, len(state["free"]) - warmup)
            if count <= 0:
                results.missing(name, "latency", run, "not enough programs without a schedule")
                continue
        if name == "schedule_delete":
            warmup, count = 0, len(state["added"])
            num_added = count
        time.sleep(args.settle)
        for _ in range(warmup):
            request()
        before = process_stats(server.pid)
        wall = time.time()
        started = time.monotonic()
        done = failures = 0
        while done < count:
            t0 = time.perf_counter()
            status = request()
            latency = (time.perf_counter() - t0) * 1000
            if status == expected_status:
                results.add(name, "latency", latency, "ms", run, done)
            else:
                failures += 1
            done += 1
            if args.max_scenario_secs and time.monotonic() - started > args.max_scenario_secs:
                break
        elapsed = time.monotonic() - started
        after = process_stats(server.pid)
        if windows is not None:
            windows.append((name, wall, time.time(), done))
            continue
        results.add(name, "requests", done, "requests", run)
        results.add(name, "failures", failures, "requests", run)
        results.add(name, "throughput", done / elapsed, "requests/s", run)
        for metric, unit in (
            ("cpu_ms", "ms"),
            ("logical_write_bytes", "bytes"),
            ("physical_write_bytes", "bytes"),
        ):
            if metric in after and metric in before:
                results.add(name, metric, after[metric] - before[metric], unit, run)
            else:
                results.missing(name, metric, run, "not readable in /proc")
    return num_added


def file_sizes(root):
    """Sizes of what mirakc stores.  Content files of records are not counted."""
    sizes = Counter()
    for directory in ("cache", "recording", "records"):
        for path in (root / directory).rglob("*"):
            if not path.is_file() or path.suffix == ".m2ts":
                continue
            if path.name.endswith(".record.json"):
                sizes["records/*.record.json"] += path.stat().st_size
            else:
                sizes[f"{directory}/{path.name}"] += path.stat().st_size
    return sizes


def add_storage_arguments(parser):
    parser.add_argument(
        "--storage", choices=["json", "sqlite"], default="json",
        help="where the binary keeps schedules and records; sqlite for B",
    )
    parser.add_argument(
        "--sqlite", action="append", default=[], metavar="KEY=VALUE",
        help="set a value in the `sqlite` section of the config, e.g. synchronous=extra",
    )


def parse_sqlite_config(settings):
    config = {}
    for setting in settings:
        key, separator, value = setting.partition("=")
        if not separator:
            raise ValueError(f"not KEY=VALUE: {setting}")
        config[key] = int(value) if value.isdigit() else value
    return config


def configure_storage(args, root):
    if args.sqlite:
        config = json.loads((root / "config.yml").read_text())
        config["sqlite"] = parse_sqlite_config(args.sqlite)
        (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")


def import_fixture(args, root, expected):
    """Makes the state of B after the import of the JSON files, which are removed then.

    The content files are moved away while mirakc imports, so that no SHA-256 is calculated in
    advance, which the other configurations have to do while they are measured.
    """
    basedir = root / "recording"
    hidden = root.parent / "hidden-content"
    contents = [path for path in basedir.rglob("*.m2ts")]
    for path in contents:
        target = hidden / path.relative_to(basedir)
        target.parent.mkdir(parents=True, exist_ok=True)
        path.rename(target)
    limits = argparse.Namespace(memory_limit=None, binary=args.binary, epg_fresh=True)
    server = Server(limits, root, args.port)
    try:
        wait_ready(server, expected, args.timeout * 4)
    finally:
        server.stop()
        for path in contents:
            (hidden / path.relative_to(basedir)).rename(path)
        shutil.rmtree(hidden, ignore_errors=True)
    if not (basedir / "mirakc.sqlite3").is_file():
        raise RuntimeError("no database: is the binary B?")
    (basedir / "schedules.v1.json").unlink()
    for path in (root / "records").glob("*.record.json"):
        path.unlink()


def prepare(args, root):
    if root.exists():
        shutil.rmtree(root)
    argv = [
        "--out", str(root), "--seed", str(args.seed), "--base-time", str(args.base_time),
        "--size", args.size, "--schedules", str(args.schedules), "--records", str(args.records),
        "--port", str(args.port), "--epg-cache",
    ]
    expected = generate.generate(generate.parse_args(argv))["expected"]
    configure_storage(args, root)
    if args.storage == "sqlite":
        import_fixture(args, root, expected)
    return expected


def startup_trial(args, root, results, run, trial):
    expected = prepare(args, root)
    cold = args.cold and drop_caches()
    if args.cold and not cold:
        results.missing("startup", "cold", run, "cannot drop the page cache; process restart only")
    server = Server(args, root, args.port)
    try:
        http_ready, data_ready = wait_ready(server, expected, args.timeout)
        results.add("startup", "http_ready", http_ready, "ms", run, trial)
        results.add("startup", "data_ready", data_ready, "ms", run, trial)
    finally:
        server.stop()


def api_run(args, root, results, run):
    expected = prepare(args, root)
    if args.cold:
        drop_caches()
    server = Server(args, root, args.port)
    try:
        wait_ready(server, expected, args.timeout)
        time.sleep(args.idle_secs)
        stats = process_stats(server.pid)
        for metric in ("rss", "pss"):
            if metric in stats:
                results.add("idle", metric, stats[metric], "bytes", run)
        current = server.cgroup.read().get("cgroup_current")
        if current is not None:
            results.add("idle", "cgroup_current", current, "bytes", run)

        run_scenarios(args, server, root, results, run)

        stats = process_stats(server.pid)
        for metric, unit in (("peak_rss", "bytes"), ("cpu_ms", "ms"), ("cpu_children_ms", "ms")):
            if metric in stats:
                results.add("whole_run", metric, stats[metric], unit, run)
    finally:
        clean, memory = server.stop()
    results.add("whole_run", "clean_shutdown", int(clean), "bool", run)
    for metric, unit in (("cgroup_peak", "bytes"), ("oom_kills", "count")):
        if metric in memory:
            results.add("whole_run", metric, memory[metric], unit, run)
        else:
            results.missing("whole_run", metric, run, server.cgroup.error or "no cgroup file")
    for name, size in sorted(file_sizes(root).items()):
        results.add("files", name, size, "bytes", run)


# syscalls

LINE = re.compile(r"^(\d+)\s+([\d.]+)\s+(.*)$")


def count_syscalls(trace_log, windows, root):
    """Counts the system calls of mirakc itself, excluding those of the commands it runs.

    `file_write_bytes` sums the return values of write calls on files of the fixture.  Unlike
    `wchar` in /proc/<pid>/io, it does not include HTTP responses and logs.
    """
    parent = {}
    execed = set()
    calls = []
    writes = []  # (pid, time, bytes)
    unfinished = {}  # pid -> time, of a write to a fixture file
    write_names = set(WRITE_CALLS.split(","))
    to_fixture = re.compile(r"^\w+\(\d+<" + re.escape(str(root)) + "/")
    first_pid = None
    with open(trace_log, errors="replace") as f:
        for line in f:
            match = LINE.match(line)
            if not match:
                continue
            pid, at, rest = int(match[1]), float(match[2]), match[3]
            if first_pid is None:
                first_pid = pid
            name = re.match(r"(?:<\.\.\. )?(\w+)", rest)
            if not name:
                continue
            name = name[1]
            if name in ("clone", "clone3", "fork", "vfork"):
                child = re.search(r"= (\d+)\s*$", rest)
                if child:
                    parent[int(child[1])] = pid
            elif name == "execve":
                if pid != first_pid:
                    execed.add(pid)
            elif name in write_names:
                if not rest.startswith("<..."):
                    if not to_fixture.match(rest):
                        continue
                    if "<unfinished" in rest:
                        unfinished[pid] = at
                        continue
                    begun = at
                elif pid in unfinished:
                    begun = unfinished.pop(pid)
                else:
                    continue
                result = re.search(r"= (\d+)\s*$", rest)
                if result:
                    writes.append((pid, begun, int(result[1])))
            elif not rest.startswith("<..."):
                calls.append((pid, at, name, rest))

    def in_command(pid):
        while pid is not None:
            if pid in execed:
                return True
            pid = parent.get(pid)
        return False

    kinds = {
        "open": "open", "openat": "open",
        "stat": "stat", "lstat": "stat", "newfstatat": "stat", "statx": "stat",
        "fsync": "fsync", "fdatasync": "fsync",
        "rename": "rename", "renameat": "rename", "renameat2": "rename",
    }
    counts = [Counter() for _ in windows]
    for pid, at, name, rest in calls:
        kind = kinds.get(name)
        if kind is None or in_command(pid):
            continue
        # Only files of the fixture matter for open and stat.
        if kind in ("open", "stat") and str(root) not in rest:
            continue
        for i, (_, begin, end, _) in enumerate(windows):
            if begin <= at <= end:
                counts[i][kind] += 1
    for pid, at, size in writes:
        if in_command(pid):
            continue
        for i, (_, begin, end, _) in enumerate(windows):
            if begin <= at <= end:
                counts[i]["file_write_bytes"] += size
    return counts


def syscall_run(args, root, results, run):
    """A separate run under strace.  Its timings are meaningless and are not recorded."""
    expected = prepare(args, root)
    trace_log = root.parent / "strace.log"
    server = Server(args, root, args.port, trace_log=trace_log)
    windows = []
    try:
        begin = time.time()
        wait_ready(server, expected, args.timeout * 4)
        time.sleep(args.idle_secs)
        windows.append(("startup", begin, time.time(), 1))
        run_scenarios(args, server, root, Results_discard(), run, windows=windows)
    finally:
        server.stop()
    for (name, _, _, done), counts in zip(windows, count_syscalls(trace_log, windows, root)):
        results.add(name, "syscall_operations", done, "operations", run)
        for kind in ("open", "stat", "fsync", "rename"):
            results.add(name, f"syscall_{kind}", counts[kind], "calls", run)
        results.add(name, "file_write_bytes", counts["file_write_bytes"], "bytes", run)


class Results_discard:
    def add(self, *args, **kwargs):
        pass

    def missing(self, *args, **kwargs):
        pass


def parse_size(text):
    units = {"K": 1024, "M": 1024**2, "G": 1024**3}
    if text and text[-1].upper() in units:
        return int(text[:-1]) * units[text[-1].upper()]
    return int(text) if text else None


SMOKE = dict(
    size="small", schedules=20, records=50, runs=2, startup_trials=2, requests=20, warmup=5,
    idle_secs=1.0, settle=0.0,
)


def current_minute():
    return int(time.time() // 60 * 60 * 1000)


def parse_args(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", required=True, help="path to a mirakc binary")
    parser.add_argument("--label", required=True, help="e.g. A, A-prime or B")
    parser.add_argument("--env-name", default="x86_64")
    parser.add_argument("--out", help="default: bench/results/adhoc/<time>-<label>-<env>")
    parser.add_argument("--build-info", help="e.g. toolchain and cargo profile, recorded as is")
    parser.add_argument("--smoke", action="store_true", help="a short run for checking the harness")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument(
        "--base-time", type=int,
        help="of the fixture; pass the same value to every configuration being compared",
    )
    parser.add_argument(
        "--refresh-base-time", action="store_true",
        help="give each run a fixture of the current time, for runs which take hours in total",
    )
    parser.add_argument("--size", choices=["small", "full"], default="full")
    parser.add_argument("--schedules", type=int, default=100)
    parser.add_argument("--records", type=int, default=1000)
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--startup-trials", type=int, default=10)
    parser.add_argument("--requests", type=int, default=1000)
    parser.add_argument("--warmup", type=int, default=100)
    parser.add_argument("--max-scenario-secs", type=float, default=0, help="0: no limit")
    parser.add_argument("--idle-secs", type=float, default=10.0)
    parser.add_argument("--settle", type=float, default=1.0)
    parser.add_argument("--timeout", type=float, default=60.0)
    parser.add_argument("--memory-limit", type=parse_size, help="e.g. 256M")
    parser.add_argument("--cold", action="store_true", help="drop the page cache before each start")
    parser.add_argument(
        "--epg-fresh", action="store_true",
        help="set MIRAKC_EPG_FRESH_PERIOD so that the initial jobs are skipped",
    )
    parser.add_argument("--syscalls", action="store_true", help="also count system calls (strace)")
    parser.add_argument("--port", type=int, default=40772)
    parser.add_argument("--workdir", help="on the filesystem to be measured")
    add_storage_arguments(parser)
    args = parser.parse_args(argv)
    if args.smoke:
        for key, value in SMOKE.items():
            if getattr(args, key) == parser.get_default(key):
                setattr(args, key, value)
    if args.refresh_base_time and args.base_time is not None:
        parser.error("--base-time and --refresh-base-time cannot be used together")
    if args.base_time is None:
        args.base_time = current_minute()
    args.binary = str(Path(args.binary).resolve())
    return args


def main():
    args = parse_args()
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    default_out = (
        Path(__file__).resolve().parents[1]
        / "results" / "adhoc" / f"{stamp}-{args.label}-{args.env_name}"
    )
    out = Path(args.out) if args.out else default_out
    out.mkdir(parents=True, exist_ok=True)
    workdir = Path(args.workdir or tempfile.gettempdir()).resolve()
    workdir = Path(tempfile.mkdtemp(prefix="mirakc-bench-", dir=workdir))
    # The same path in every trial, so that the fixture is the same bytes.
    root = workdir / "fixture"
    results = Results(out)
    try:
        env = environment(args, workdir)
        env["fixture"] = dict(
            seed=args.seed, base_time=args.base_time, size=args.size,
            schedules=args.schedules, records=args.records,
        )
        env["load"] = dict(
            runs=args.runs, startup_trials=args.startup_trials, requests=args.requests,
            warmup=args.warmup, max_scenario_secs=args.max_scenario_secs, cold=args.cold,
        )
        (out / "env.json").write_text(json.dumps(env, indent=2) + "\n")
        for run in range(args.runs):
            if args.refresh_base_time:
                args.base_time = current_minute()
                env["fixture"].setdefault("base_time_of_runs", []).append(args.base_time)
                (out / "env.json").write_text(json.dumps(env, indent=2) + "\n")
            for trial in range(args.startup_trials):
                startup_trial(args, root, results, run, trial)
            api_run(args, root, results, run)
            if run == 0:
                env["sqlite_version"] = sqlite_version(workdir / "mirakc.log")
                env["sqlite_compile_options"] = sqlite_compile_options(workdir / "mirakc.log")
                (out / "env.json").write_text(json.dumps(env, indent=2) + "\n")
            print(f"run {run + 1}/{args.runs} done", file=sys.stderr)
        if args.syscalls:
            if shutil.which("strace"):
                syscall_run(args, root, results, 0)
            else:
                results.missing("syscalls", "all", 0, "strace is not installed")
        results.summarize(env)
    except BaseException:
        log = workdir / "mirakc.log"
        if log.exists():
            shutil.copy(log, out / "mirakc-failed.log")
        raise
    finally:
        shutil.rmtree(workdir, ignore_errors=True)
    print(out)


if __name__ == "__main__":
    main()
