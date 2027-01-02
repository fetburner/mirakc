#!/usr/bin/env python3
"""Crashes mirakc, or breaks its recording, and checks what is left and whether it resumes.

Run from the repository root.  The binaries are built with the fault points added by fault.py.

    python3 bench/results/148/crash.py --binary current=PATH --binary resume=PATH --out runs.jsonl
"""

import argparse
import hashlib
import json
import os
import random
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "harness"))

import recording  # noqa: E402
import run  # noqa: E402
import ts  # noqa: E402

PORT = 40774
# label: (binary, MIRAKC_RESUME)
CONFIGS = {"current": ("current", "off"), "append": ("resume", "append"),
           "segment": ("resume", "segment")}
# scenario: trials
SCENARIOS = {
    "before-create": 3, "after-create": 3, "before-save": 3, "random-kill": 5,
    "after-stop-input": 3, "after-stop-user": 3, "after-commit": 3, "input-loss": 3,
    "enospc": 3, "content-eio": 3, "db-down": 3, "db-unknown": 3, "cancel-backoff": 3,
    "normal": 5,
}


def alive_tuners(pgid):
    """The fake tuner processes which were started by the mirakc of the process group.

    The jobs which collect EPG data use them as well as the recordings.
    """
    pids = []
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit():
            continue
        try:
            argv = (entry / "cmdline").read_bytes().split(b"\0")
            if os.getpgid(int(entry.name)) != pgid:
                continue
            state = (entry / "stat").read_text().rsplit(") ", 1)[1][0]
        except (OSError, ProcessLookupError):
            continue
        if state != "Z" and any(a.endswith(b"paced_tuner.py") for a in argv[:3]):
            pids.append(int(entry.name))
    return pids


def contents(root):
    return {p: p.stat().st_size for p in (root / "recording").rglob("*.m2ts")}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def packets(data):
    checker = ts.Checker()
    checker.feed(data)
    return checker


class Trial:
    def __init__(self, args, config, scenario, rep, workdir):
        self.label = config
        binary, self.mode = CONFIGS[config]
        self.binary = args.binaries[binary]
        self.scenario = scenario
        self.rep = rep
        self.root = workdir / "fixture"
        self.rng = random.Random(f"{scenario}:{rep}")
        self.args = recording.parse_args([
            "--binary", self.binary, "--label", config, "--size", "small", "--schedules", "0",
            "--records", "0", "--concurrent", "1", "--streams", "0", "--epg-update-secs", "0",
            "--port", str(PORT),
        ])
        self.server = None
        self.out = {"config": config, "scenario": scenario, "rep": rep}
        self.max_growing = 0
        self.sizes = {}
        self.grown_at = {}
        self.mounted = None

    def start(self, fault=None):
        os.environ["MIRAKC_RESUME"] = self.mode
        os.environ.pop("MIRAKC_FAULT", None)
        if fault:
            os.environ["MIRAKC_FAULT"] = fault
        with socket.socket() as probe:
            if probe.connect_ex(("127.0.0.1", PORT)) == 0:
                raise RuntimeError(f"something else is listening on port {PORT}")
        self.server = run.Server(self.args, self.root, PORT)

    def ready(self):
        def check():
            return self.server.request("GET", "/api/programs")[0] == 200
        return self.server.wait_until(check, 30)

    def get(self, path):
        status, body = self.server.request("GET", path)
        if status != 200:
            raise RuntimeError(f"GET {path}: {status}")
        return json.loads(body)

    def observe(self):
        """Counts the content files which are written at the same time."""
        now = time.monotonic()
        for path, size in contents(self.root).items():
            if size > self.sizes.get(path, size):
                self.grown_at[path] = now
            self.sizes[path] = size
        growing = sum(now - at < 0.2 for at in self.grown_at.values())
        self.max_growing = max(self.max_growing, growing)

    def wait(self, check, timeout):
        """Returns the seconds until `check` holds, or None."""
        started = time.monotonic()
        while time.monotonic() - started < timeout:
            self.observe()
            if check():
                return time.monotonic() - started
            time.sleep(0.02)
        return None

    def pause(self, seconds):
        self.wait(lambda: False, seconds)

    def kill(self):
        os.kill(self.server.pid, signal.SIGKILL)
        self.server.process.wait()
        self.clean_up()

    def clean_up(self):
        """Stops what is left of the process group of the mirakc which has exited."""
        try:
            os.killpg(self.server.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        self.server.conn = None
        self.server.log.close()
        self.server.cgroup.close()
        shutil.copy(self.server.log_path, self.root.parent / f"mirakc-{time.monotonic_ns()}.log")

    def choose(self):
        now = time.time() * 1000
        programs = [
            p for p in self.get("/api/programs")
            if p["startAt"] <= now and p["startAt"] + (p["duration"] or 0) > now + 600_000
        ]
        return sorted(p["id"] for p in programs)[0]

    def add_schedule(self):
        status, body = self.server.request("POST", "/api/recording/schedules", {
            "programId": self.program, "options": {"contentPath": f"t/{self.program}.m2ts"},
        })
        if status != 201:
            raise RuntimeError(f"POST a schedule: {status} {body[:300]!r}")

    def recorded(self):
        return sum(contents(self.root).values())

    def snapshot(self):
        self.before = {p: p.read_bytes() for p in contents(self.root)}
        # What was written before the break doesn't count as being written at the same time.
        self.sizes = {p: len(d) for p, d in self.before.items()}
        self.grown_at = {}

    def restart_and_watch(self, timeout=12.0):
        """Starts again without faults, and measures when new data appears in a file."""
        before = {p: len(d) for p, d in self.before.items()}
        started = time.monotonic()
        self.start()

        def grown():
            return any(size > before.get(p, 0) for p, size in contents(self.root).items())

        resumed = self.wait(grown, timeout)
        self.out["resume_ms"] = None if resumed is None else round(
            (time.monotonic() - started) * 1000)
        self.ready()

    def gap(self, after_ns):
        """Seconds between the last packet before the break and the first one after it."""
        last = max((packets(d).last_time_ns or 0 for d in self.before.values()), default=0)
        firsts = []
        for path in contents(self.root):
            data = path.read_bytes()[len(self.before.get(path, b"")):]
            first = packets(data).first_time_ns
            if first and first >= after_ns:
                firsts.append(first)
        if not firsts:
            return None
        return round((min(firsts) - (last or after_ns)) / 1e9, 3)

    def finish(self, stop=True):
        """Stops the recording as a client does, and collects what is left."""
        if stop:
            self.server.conn = None
            for recorder in self.get("/api/recording/recorders"):
                self.server.request(
                    "DELETE", f"/api/recording/recorders/{recorder['programId']}")
            self.wait(
                lambda: all(r["recording"]["status"] != "recording"
                            for r in self.get("/api/recording/records")), 10)
        records = self.get("/api/recording/records")
        schedules = self.get("/api/recording/schedules")
        recorders = self.get("/api/recording/recorders")
        self.out["records"] = [
            {
                "status": r["recording"]["status"],
                "reason": (r["recording"].get("failedReason") or {}).get("type"),
                "path": r["content"]["path"].rsplit("/", 1)[-1],
                "length": r["content"].get("length"),
            }
            for r in sorted(records, key=lambda r: r["recording"]["startTime"])
        ]
        self.out["schedules"] = [
            {"state": s["state"], "reason": (s.get("failedReason") or {}).get("type")}
            for s in schedules
        ]
        self.out["stale_recording"] = sum(
            r["status"] == "recording" for r in self.out["records"]) if not recorders else 0
        paths = {r["path"] for r in self.out["records"]}
        self.out["orphan_files"] = sorted(
            p.name for p in contents(self.root) if p.name not in paths)
        clean, _ = self.server.stop()
        self.out["clean_shutdown"] = clean
        self.server = None

    def check_preserved(self):
        lost = 0
        for path, data in self.before.items():
            now = path.read_bytes() if path.exists() else b""
            if now[:len(data)] != data:
                lost += len(data)
        self.out["lost_bytes"] = lost
        self.out["bytes_at_break"] = sum(len(d) for d in self.before.values())
        self.out["partial_tail"] = sum(len(d) % ts.PACKET_SIZE for d in self.before.values())
        # Interleaved writers would change the tuner more often than once per restart, and repeat
        # sequence numbers.
        checkers = [packets(p.read_bytes()) for p in contents(self.root)]
        self.out["tuner_changes"] = sum(c.tuner_changes for c in checkers)
        self.out["repeated_packets"] = sum(c.repeated_packets for c in checkers)
        self.out["lost_packets"] = sum(c.lost_packets for c in checkers)

    # scenarios

    def crash(self, fault):
        """A SIGKILL at a fault point, or at a random time."""
        self.start(fault)
        self.ready()
        self.program = self.choose()
        try:
            self.add_schedule()
        except OSError:
            pass  # killed before the response
        if fault is None:
            self.wait(lambda: self.recorded() > 0, 10)
            self.pause(self.rng.uniform(2, 6))
            self.break_at_ns = time.time_ns()
            self.kill()
        else:
            if self.wait(lambda: self.server.process.poll() is not None, 20) is None:
                raise RuntimeError(f"{fault} was not reached")
            self.break_at_ns = time.time_ns()
            self.clean_up()
        self.after_crash()

    def after_crash(self):
        self.snapshot()
        time.sleep(1)  # the delay of a supervisor
        self.restart_and_watch()
        self.pause(3)
        self.out["gap_s"] = self.gap(self.break_at_ns)
        self.finish()
        self.check_preserved()

    def crash_after_stop(self, fault, by_user):
        """A SIGKILL after the recording pipeline has ended."""
        self.start(fault)
        self.ready()
        self.program = self.choose()
        self.add_schedule()
        self.wait(lambda: self.recorded() > 0, 10)
        self.pause(3)
        self.break_at_ns = time.time_ns()
        if by_user:
            try:
                self.server.request("DELETE", f"/api/recording/recorders/{self.program}")
            except (OSError, run.http.client.HTTPException):
                pass
        else:
            for pid in alive_tuners(self.server.pid):
                os.kill(pid, signal.SIGKILL)
        if self.wait(lambda: self.server.process.poll() is not None, 20) is None:
            raise RuntimeError(f"{fault} was not reached")
        self.clean_up()
        self.after_crash()

    def input_loss(self):
        self.start()
        self.ready()
        self.program = self.choose()
        self.add_schedule()
        self.wait(lambda: self.recorded() > 0, 10)
        self.pause(3)
        tuners = alive_tuners(self.server.pid)
        for pid in tuners:
            os.kill(pid, signal.SIGKILL)
        self.break_at_ns = time.time_ns()
        self.pause(0.3)
        self.snapshot()
        size = self.recorded()
        resumed = self.wait(lambda: self.recorded() > size, 15)
        self.out["resume_ms"] = None if resumed is None else round((resumed + 0.3) * 1000)
        self.pause(3)
        self.out["gap_s"] = self.gap(self.break_at_ns)
        self.finish()
        self.check_preserved()

    def content_eio(self):
        self.start("content-eio")
        self.ready()
        self.program = self.choose()
        self.add_schedule()
        self.wait(lambda: self.recorded() > 1_000_000, 10)
        # The error comes after 2 MB, that is, about 1 s.
        self.pause(1.5)
        self.break_at_ns = time.time_ns()
        self.snapshot()
        self.pause(6)
        self.finish()
        self.check_preserved()
        self.out["grew_after_error"] = any(
            size > len(self.before.get(p, b"")) + 1_000_000
            for p, size in contents(self.root).items())

    def enospc(self, cancel):
        target = self.root / "recording" / "t"
        target.mkdir()
        subprocess.run(
            ["mount", "-t", "tmpfs", "-o", "size=3m", "tmpfs", str(target)], check=True)
        self.mounted = target
        self.start()
        self.ready()
        self.program = self.choose()
        self.add_schedule()
        if cancel:
            # Cancel while the second retry is waiting.
            self.wait(lambda: "Retry the recording" in self.log_text(), 10)
            self.pause(4)
            status, _ = self.server.request(
                "DELETE", f"/api/recording/schedules/{self.program}")
            self.out["cancel_status"] = status
        self.pause(25)
        log = self.log_text()
        self.out["starts"] = log.count("Start recording")
        self.finish()
        self.before = {}

    def log_text(self):
        return self.server.log_path.read_text(errors="replace")

    def db_down(self):
        """The database cannot be written after the schedule is added."""
        self.start("db-down")
        self.ready()
        self.program = self.choose()
        self.add_schedule()
        self.out["started_without_db"] = self.wait(lambda: self.recorded() > 0, 10) is not None
        self.pause(3)
        self.break_at_ns = time.time_ns()
        self.kill()
        self.after_crash()

    def db_unknown(self):
        """The saving at the start is committed but reported as failed."""
        self.start("db-unknown")
        self.ready()
        self.program = self.choose()
        self.add_schedule()
        self.wait(lambda: self.recorded() > 0, 10)
        self.pause(3)
        self.break_at_ns = time.time_ns()
        self.kill()
        self.after_crash()

    def normal(self):
        self.start()
        self.ready()
        self.program = self.choose()
        self.pause(3)
        started = time.perf_counter()
        status, _ = self.server.request(
            "POST", "/api/recording/recorders", {"programId": self.program, "options": {}})
        self.out["start_request_ms"] = round((time.perf_counter() - started) * 1000, 2)
        if status != 201:
            raise RuntimeError(f"POST a recorder: {status}")
        self.pause(8)
        for line in Path(f"/proc/{self.server.pid}/smaps_rollup").read_text().splitlines():
            if line.startswith("Anonymous:"):
                self.out["anon_mib"] = round(int(line.split()[1]) / 1024, 1)
        self.before = {}
        self.finish()

    def run(self):
        recording.prepare(self.args, self.root)
        try:
            name = self.scenario
            if name in ("before-create", "after-create", "before-save"):
                self.crash(name)
            elif name == "random-kill":
                self.crash(None)
            elif name == "after-stop-input":
                self.crash_after_stop("after-stop", by_user=False)
            elif name == "after-stop-user":
                self.crash_after_stop("after-stop", by_user=True)
            elif name == "after-commit":
                self.crash_after_stop("after-commit", by_user=True)
            elif name == "input-loss":
                self.input_loss()
            elif name == "content-eio":
                self.content_eio()
            elif name in ("enospc", "cancel-backoff"):
                self.enospc(name == "cancel-backoff")
            elif name == "db-down":
                self.db_down()
            elif name == "db-unknown":
                self.db_unknown()
            else:
                self.normal()
            self.out["max_growing"] = self.max_growing
        except Exception as err:  # reported as a failed trial
            self.out["error"] = f"{type(err).__name__}: {err}"
        finally:
            if self.server is not None:
                if self.server.process.poll() is None:
                    self.server.stop()
                else:
                    self.clean_up()
            if self.mounted:
                subprocess.run(["umount", str(self.mounted)], check=True)
        return self.out


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", action="append", required=True, help="current=PATH, resume=PATH")
    parser.add_argument("--out", required=True)
    parser.add_argument("--configs", default=",".join(CONFIGS))
    parser.add_argument("--scenarios", default=",".join(SCENARIOS))
    parser.add_argument("--trials", type=int, help="instead of the numbers of the budgets")
    parser.add_argument("--keep", help="keep the fixtures and logs here")
    args = parser.parse_args()
    args.binaries = dict(b.split("=", 1) for b in args.binary)
    for scenario in args.scenarios.split(","):
        for rep in range(args.trials or SCENARIOS[scenario]):
            for config in args.configs.split(","):
                if scenario == "cancel-backoff" and config == "current":
                    continue
                workdir = Path(tempfile.mkdtemp(prefix=f"crash-{scenario}-{config}-", dir=args.keep))
                out = Trial(args, config, scenario, rep, workdir).run()
                with open(args.out, "a") as f:
                    f.write(json.dumps(out) + "\n")
                print(json.dumps(out), flush=True)
                if not args.keep:
                    shutil.rmtree(workdir, ignore_errors=True)


if __name__ == "__main__":
    main()
