#!/usr/bin/env python3
"""Injects failures and process death into a mirakc binary and checks the contract (issue #24).

The contract is the table in docs/sqlite-evaluation.md.  Each scenario runs on a new fixture and a
new process.  Linux only, needs strace and the permission to attach to a process.  See
bench/README.md.

Exit status: 0 if the contract holds in all the scenarios, 1 if it is violated, 2 if a scenario
could not be checked.
"""

import argparse
import fnmatch
import http.client
import json
import os
import shlex
import shutil
import signal
import socket
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time
import traceback
from datetime import datetime, timezone
from pathlib import Path

import recording
import run
from inject import Injection, NotInjected

FAULTS = {
    f"{call}-{error.lower()}": (call, f"error={error}")
    for call in ("write", "fsync", "rename")
    for error in ("ENOSPC", "EIO")
}
# The path of a new record is not known in advance.  Without a path, a failure of write() would
# also break sockets, so only fsync() and rename() are made to fail.
ANY_PATH_FAULTS = [name for name in FAULTS if not name.startswith("write")]
KILL_POINTS = ["before-write", "before-rename", "after-rename"]
BIG_CONTENT = 1_500_000_000
SCENARIOS = {}


class NotApplicable(Exception):
    """The scenario has no meaning for the storage of the binary."""


def scenario(name, variants=(None,), **fixture):
    """Registers a scenario, once for each variant."""

    def register(function):
        for variant in variants:
            key = name if variant is None else f"{name}/{variant}"
            SCENARIOS[key] = (function, variant, fixture)
        return function

    return register


class Events:
    """The server sent events, received in a thread."""

    def __init__(self, port):
        self.received = []
        conn = http.client.HTTPConnection("127.0.0.1", port, timeout=600)
        conn.request("GET", "/events")
        # getresponse() forgets the socket of a connection which is not reused.
        self.sock = conn.sock
        self.response = conn.getresponse()
        self.thread = threading.Thread(target=self._read, daemon=True)
        self.thread.start()

    def _read(self):
        name = None
        try:
            for line in self.response:
                line = line.decode().rstrip("\n")
                if line.startswith("event:"):
                    name = line[6:].strip()
                elif line.startswith("data:") and name:
                    self.received.append((name, json.loads(line[5:])))
                    name = None
        except Exception:  # the server died or the connection was closed
            pass

    def of(self, name):
        return [data for event, data in self.received if event == name]

    def wait(self, *names, timeout=15):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if any(self.of(name) for name in names):
                return True
            time.sleep(0.05)
        return False

    def close(self):
        self.sock.shutdown(socket.SHUT_RDWR)
        self.thread.join(timeout=10)


class Mirakc:
    """A fixture and the mirakc process on it, which can be killed and restarted."""

    def __init__(self, args, workdir, options):
        self.args = args
        self.workdir = workdir
        self.root = workdir / "fixture"
        self.options = options
        self.server = None
        self.injections = 0
        fixture = argparse.Namespace(
            seed=args.seed, base_time=int(time.time() // 60 * 60 * 1000), size="small",
            schedules=options.get("schedules", 40), records=options.get("records", 10),
            port=args.port, concurrent=2, streams=0, rate=200_000, drop_every=0,
            epg_update_secs=options.get("epg_update_secs", 0),
            # The fixture is imported by the first start of each scenario.
            storage="json", sqlite=[],
        )
        recording.prepare(fixture, self.root)
        config = json.loads((self.root / "config.yml").read_text())
        if args.sqlite:
            config["sqlite"] = run.parse_sqlite_config(args.sqlite)
        config["pre-filters"] = {
            "fail": {"command": "false"},
            "retry": {"command": "sh -c 'exit 222'"},
        }
        (self.root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")

    @property
    def schedules_path(self):
        return self.root / "recording" / "schedules.v1.json"

    @property
    def epg_path(self):
        return self.root / "cache" / "schedules.json"

    def record_path(self, record_id):
        return self.root / "records" / f"{record_id}.record.json"

    def content_path(self, record):
        return self.root / "recording" / record["content"]["path"]

    # Storage.  B keeps schedules and records in a database instead of the JSON files.

    @property
    def sqlite(self):
        return self.args.storage == "sqlite"

    @property
    def database_path(self):
        return self.root / "recording" / "mirakc.sqlite3"

    def database_files(self):
        return [
            self.database_path.with_name(self.database_path.name + suffix)
            for suffix in ("", "-wal", "-journal")
        ]

    def is_stored(self, path):
        """Whether `path` is one of the JSON files which the database replaces."""
        return path == self.schedules_path or path.parent == self.root / "records"

    def saved(self, *json_paths):
        """The files to make a save fail on.  None means any file."""
        return self.database_files() if self.sqlite else list(json_paths)

    def query(self, sql, *params):
        """Reads a copy of the database, which leaves the files of mirakc as they are."""
        with tempfile.TemporaryDirectory(dir=self.workdir) as directory:
            for path in self.database_files():
                if path.exists():
                    shutil.copy(path, Path(directory) / path.name)
            db = sqlite3.connect(Path(directory) / self.database_path.name)
            try:
                return db.execute(sql, params).fetchall()
            finally:
                db.close()

    def record_data(self, record_id):
        """The saved record, or None."""
        if not self.sqlite:
            try:
                return json.loads(self.record_path(record_id).read_text())
            except FileNotFoundError:
                return None
        rows = self.query("SELECT data FROM records WHERE id = ?", record_id)
        return json.loads(rows[0][0]) if rows else None

    def record_saved(self, record_id):
        if not self.sqlite:
            return self.record_path(record_id).exists()
        return bool(self.query("SELECT 1 FROM records WHERE id = ?", record_id))

    def start(self, settle=True):
        limits = argparse.Namespace(
            memory_limit=None, binary=self.args.binary, epg_fresh=False
        )
        self.server = run.Server(limits, self.root, self.args.port)
        self.server.wait_until(
            lambda: self.server.request("GET", "/api/version", timeout=10)[0] == 200,
            self.args.timeout,
        )
        if settle:
            self.settle()
        return self

    def settle(self):
        """Waits until the jobs at startup are done and nothing is logged for a while."""
        deadline = time.monotonic() + self.args.timeout
        size = -1
        while time.monotonic() < deadline:
            log = self.server.log_path.read_bytes()
            done = b'Done job="update-schedules"' in log
            if done and len(log) == size:
                return
            size = len(log)
            # With periodic EPG updates, the log is never quiet for long.
            time.sleep(0.7)
        raise TimeoutError("mirakc does not settle down")

    def kill(self):
        os.killpg(self.server.pid, signal.SIGKILL)
        self.server.process.wait()
        self.stop()

    def stop(self):
        if self.server:
            self.server.stop()
            self.server = None

    def restart(self, settle=True):
        self.stop()
        return self.start(settle)

    def restart_after_failure(self):
        """A failed commit of SQLite may come back after a crash, but not after a shutdown."""
        if not self.sqlite:
            return self.restart()
        self.kill()
        return self.start()

    def died(self, timeout=15):
        try:
            self.server.process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            return False
        return True

    def inject(self, call, what, paths=()):
        self.injections += 1
        log = self.workdir / f"strace-{self.injections}.log"
        return Injection(self.server.pid, log, call, what, paths)

    def fault(self, name, paths=()):
        call, what = FAULTS[name]
        if self.sqlite and call == "rename" and self.database_path in paths:
            raise NotApplicable("SQLite does not replace files by rename")
        return self.inject(call, what, paths=paths)

    # API

    def request(self, method, path, body=None):
        """The status is None if the connection is lost."""
        client = recording.Client(self.args.port)
        try:
            status, data = client.request(method, path, body)
        except Exception:
            return None, None
        try:
            return status, json.loads(data) if data else None
        except ValueError:
            return status, data

    def get(self, path):
        status, data = self.request("GET", path)
        if status != 200:
            raise RuntimeError(f"GET {path}: {status}")
        return data

    def schedules(self):
        return {s["program"]["id"]: s for s in self.get("/api/recording/schedules")}

    def history(self):
        return {s["program"]["id"]: s for s in self.get("/api/recording/history")}

    def recorders(self):
        return {r["programId"] for r in self.get("/api/recording/recorders")}

    def records(self):
        return {r["id"]: r for r in self.get("/api/recording/records")}

    def records_of(self, program_id):
        return [r for r in self.records().values() if r["program"]["id"] == program_id]

    def new_programs(self, count=1):
        """Programs far in the future without a schedule, on different channels."""
        used = set(self.schedules()) | set(self.history())
        soon = time.time() * 1000 + 3 * 3_600_000
        channel_of = {
            s["id"]: (s["channel"]["type"], s["channel"]["channel"])
            for s in self.get("/api/services")
        }
        picked = {}
        for program in self.get("/api/programs"):
            channel = channel_of.get(program["id"] // 100_000)
            if channel and channel not in picked and program["startAt"] > soon:
                if program["id"] not in used:
                    picked[channel] = program["id"]
        if len(picked) < count:
            raise RuntimeError("not enough programs")
        return list(picked.values())[:count]

    def start_recording(self, program_id, **options):
        return self.request(
            "POST", "/api/recording/recorders", {"programId": program_id, "options": options}
        )[0]

    def broken_files(self):
        """Saved files which cannot be parsed."""
        paths = [self.schedules_path]
        paths += [self.root / "cache" / f"{n}.json" for n in ("services", "clocks", "schedules")]
        broken = []
        for path in paths:
            try:
                json.loads(path.read_bytes())
            except FileNotFoundError:
                pass
            except ValueError:
                broken.append(f"{path.name} is broken")
        if self.sqlite and self.database_path.exists():
            try:
                result = self.query("PRAGMA integrity_check")
            except sqlite3.DatabaseError as err:
                result = str(err)
            if result != [("ok",)]:
                broken.append(f"the database is broken: {result}")
        return broken


def wait_for(check, timeout=15, message="timed out"):
    deadline = time.monotonic() + timeout
    while not check():
        if time.monotonic() > deadline:
            raise TimeoutError(message)
        time.sleep(0.05)


def inode(path):
    try:
        return path.stat().st_ino
    except FileNotFoundError:
        return None


def kill_while_saving(m, point, path, trigger):
    """Kills mirakc at `point` of the atomic replacement of `path` which `trigger()` causes.

    For the database, the points are those of a commit: before writing to the WAL, before
    fdatasync() of it, and after that but before the response.
    """
    if m.sqlite and m.is_stored(path):
        return kill_while_committing(m, point, trigger)
    new_path = path.with_name(path.name + ".new")
    if point == "before-write":
        injection = m.inject("write", "signal=SIGKILL", [new_path])
    elif point == "before-rename":
        injection = m.inject("rename", "signal=SIGKILL", [new_path])
    else:
        injection = m.inject("rename", "delay_exit=10000000", [new_path])
    with injection:
        before = inode(path)
        thread = threading.Thread(target=trigger, daemon=True)
        thread.start()
        if point == "after-rename":
            wait_for(lambda: inode(path) != before, message=f"{path.name} is not replaced")
            os.killpg(m.server.pid, signal.SIGKILL)
        if not m.died():
            raise NotInjected(f"mirakc was not killed {point} of {path.name}")
    thread.join(timeout=15)


def modified_at(path):
    try:
        return path.stat().st_mtime_ns
    except FileNotFoundError:
        return None


def kill_while_committing(m, point, trigger):
    wal = m.database_path.with_name(m.database_path.name + "-wal")
    if point == "before-write":
        injection = m.inject("write", "signal=SIGKILL", m.database_files())
    elif point == "before-rename":
        injection = m.inject("fsync", "signal=SIGKILL", m.database_files())
    else:
        injection = m.inject("fsync", "delay_exit=10000000", m.database_files())
    with injection:
        before = modified_at(wal)
        thread = threading.Thread(target=trigger, daemon=True)
        thread.start()
        if point == "after-rename":
            wait_for(lambda: injection.log().count("sync(") > 0 and modified_at(wal) != before,
                     message="nothing is committed")
            time.sleep(1)
            os.killpg(m.server.pid, signal.SIGKILL)
        if not m.died():
            raise NotInjected(f"mirakc was not killed {point} of a commit")
    thread.join(timeout=15)


# schedules


def schedule_operation(m, operation):
    """Prepares the operation.  Returns (request, IDs before, IDs after, the list to check)."""
    if operation == "add":
        [program_id] = m.new_programs()
        before = set(m.schedules())
        request = ("POST", "/api/recording/schedules", {"programId": program_id, "options": {
            "contentPath": "faults.m2ts"}})
        return request, before, before | {program_id}, m.schedules
    if operation == "delete":
        before = set(m.schedules())
        program_id = sorted(before)[0]
        request = ("DELETE", f"/api/recording/schedules/{program_id}", None)
        return request, before, before - {program_id}, m.schedules
    if operation == "clear":
        request = ("DELETE", "/api/recording/schedules", None)
        return request, set(m.schedules()), set(), m.schedules
    if operation == "delete-tag":
        for n, program_id in enumerate(m.new_programs(2)):
            status, _ = m.request("POST", "/api/recording/schedules", {
                "programId": program_id, "options": {"contentPath": f"tag-{n}.m2ts"},
                "tags": ["faults"]})
            if status != 201:
                raise RuntimeError(f"cannot add a schedule: {status}")
        schedules = m.schedules()
        tagged = {i for i, s in schedules.items() if "faults" in s["tags"]}
        request = ("DELETE", "/api/recording/schedules?tag=faults", None)
        return request, set(schedules), set(schedules) - tagged, m.schedules
    assert operation == "delete-history"
    before = set(m.history())
    if not before:
        raise RuntimeError("the fixture has no history")
    return ("DELETE", "/api/recording/history", None), before, set(), m.history


SCHEDULE_OPERATIONS = ["add", "delete", "clear", "delete-tag", "delete-history"]


@scenario("schedule", [f"{o}/{f}" for o in SCHEDULE_OPERATIONS for f in FAULTS], schedules=60)
def schedule_fault(m, variant):
    operation, fault = variant.split("/")
    m.start()
    request, before, after, listed = schedule_operation(m, operation)
    with m.fault(fault, m.saved(f"{m.schedules_path}.new")) as injection:
        status, _ = m.request(*request)
        current = set(listed())
    injection.require()
    violations = []
    if status is not None and status < 300:
        violations.append(f"{status} although the save failed")
        m.restart_after_failure()
        if set(listed()) != after:
            violations.append("the change is lost by a restart")
    else:
        if current != before:
            violations.append(f"{status}, but the change remains in memory")
        if operation == "add":
            retry, _ = m.request(*request)
            if retry != 201:
                violations.append(f"the retry is answered with {retry}")
            before = after
        m.restart_after_failure()
        if set(listed()) != before:
            violations.append("the state after a restart differs")
    return violations + m.broken_files()


@scenario("schedule-kill", [f"{o}/{p}" for o in SCHEDULE_OPERATIONS for p in KILL_POINTS],
          schedules=60)
def schedule_kill(m, variant):
    operation, point = variant.split("/")
    m.start()
    request, before, after, _ = schedule_operation(m, operation)
    kill_while_saving(m, point, m.schedules_path, lambda: m.request(*request))
    violations = m.broken_files()
    m.restart()
    current = set(m.history() if operation == "delete-history" else m.schedules())
    if current not in (before, after):
        violations.append(f"neither before nor after: {len(current)} of {len(before)} schedules")
    return violations


# recording


def check_consistency(m, program_id):
    """The schedule and the record of a program must agree after a restart."""
    records = m.records_of(program_id)
    states = [r["recording"]["status"] for r in records]
    schedule = m.history().get(program_id) or m.schedules().get(program_id)
    state = schedule["state"] if schedule else None
    violations = []
    if "recording" in states:
        violations.append("the record is still `recording` without a recorder")
    if state == "recording":
        violations.append("the schedule is still `recording` without a recorder")
    if records and schedule is None:
        violations.append(f"a record ({states}) without its schedule")
    if state in ("finished", "failed") and states and states != [state]:
        violations.append(f"the schedule is {state}, but the record is {states}")
    return violations


@scenario("record-start", ANY_PATH_FAULTS)
def record_start_fault(m, fault):
    m.start()
    [program_id] = m.new_programs()
    # A new subscriber receives `recording.record-saved` for each of the existing records.
    existing = set(m.records())
    events = Events(m.args.port)
    with m.fault(fault, m.saved()) as injection:
        status = m.start_recording(program_id)
        time.sleep(0.5)
        recorders = m.recorders()
        records = m.records_of(program_id)
        schedule = m.schedules().get(program_id)
        saved = [e for e in events.of("recording.record-saved")
                 if e["recordId"] not in existing]
    injection.require()
    violations = []
    if status is not None and status < 300:
        violations.append(f"{status} although the saves failed")
    else:
        if recorders:
            violations.append("recording although the request failed")
        if records or schedule:
            violations.append("the schedule or the record remains although the request failed")
    if saved:
        violations.append("recording.record-saved although nothing is saved")
    m.kill()
    m.start()
    if status is None or status >= 300:
        left = m.records_of(program_id) or program_id in (m.schedules() | m.history())
        if left:
            violations.append("the schedule or the record comes back after a crash")
    return violations + check_consistency(m, program_id) + m.broken_files()


def recording_of(m, program_id):
    """Starts a recording which has some content."""
    status = m.start_recording(program_id)
    if status != 201:
        raise RuntimeError(f"cannot start recording: {status}")
    wait_for(lambda: m.records_of(program_id), message="no record")
    [record] = m.records_of(program_id)
    wait_for(lambda: inode(m.content_path(record)) is not None
             and m.content_path(record).stat().st_size > 0, message="no content")
    return record


@scenario("record-stop", ANY_PATH_FAULTS)
def record_stop_fault(m, fault):
    m.start()
    [program_id] = m.new_programs()
    record = recording_of(m, program_id)
    events = Events(m.args.port)
    with m.fault(fault, m.saved()) as injection:
        status, _ = m.request("DELETE", f"/api/recording/recorders/{program_id}")
        events.wait("recording.stopped", "recording.record-broken", timeout=5)
        time.sleep(0.5)
        saved = [e for e in events.of("recording.record-saved")
                 if e["recordId"] == record["id"] and e["recordingStatus"] == "finished"]
        stopped = events.of("recording.stopped")
        broken = events.of("recording.record-broken")
    injection.require()
    violations = []
    if saved or stopped:
        violations.append("success events (record-saved/stopped) although nothing is saved")
    if not broken:
        violations.append("no recording.record-broken")
    if not m.content_path(record).exists():
        violations.append("the content is removed")
    m.restart()
    return violations + check_consistency(m, program_id) + m.broken_files()


@scenario("record-stop-kill", [f"{f}/{p}" for f in ("record", "schedules") for p in KILL_POINTS])
def record_stop_kill(m, variant):
    target, point = variant.split("/")
    m.start()
    [program_id] = m.new_programs()
    record = recording_of(m, program_id)
    path = m.record_path(record["id"]) if target == "record" else m.schedules_path
    kill_while_saving(
        m, point, path,
        lambda: m.request("DELETE", f"/api/recording/recorders/{program_id}"),
    )
    violations = m.broken_files()
    m.start()
    if not m.content_path(record).exists():
        violations.append("the content is removed")
    return violations + check_consistency(m, program_id)


@scenario("record-start-kill", ["record"] + [f"schedules/{p}" for p in KILL_POINTS])
def record_start_kill(m, variant):
    m.start()
    [program_id] = m.new_programs()
    if variant == "record" and m.sqlite:
        kill_while_committing(m, "before-write", lambda: m.start_recording(program_id))
    elif variant == "record":
        # The first file replaced by the request is the new record.
        with m.inject("rename", "signal=SIGKILL"):
            m.start_recording(program_id)
            if not m.died():
                raise NotInjected("mirakc was not killed while saving the record")
    else:
        kill_while_saving(
            m, variant.split("/")[1], m.schedules_path, lambda: m.start_recording(program_id)
        )
    violations = m.broken_files()
    m.start()
    return violations + check_consistency(m, program_id)


@scenario("recording-process-death")
def recording_process_death(m, _):
    """The recorder is lost together with the process (#8)."""
    m.start()
    [program_id] = m.new_programs()
    record = recording_of(m, program_id)
    m.kill()
    m.start()
    violations = check_consistency(m, program_id)
    if not m.content_path(record).exists():
        violations.append("the content is removed")
    status, _ = m.request("DELETE", f"/api/recording/records/{record['id']}?purge=true")
    if status != 200:
        violations.append(f"the record cannot be removed: {status}")
    return violations + m.broken_files()


@scenario("record-failure", ["none"] + ANY_PATH_FAULTS)
def record_failure(m, fault):
    """The recording pipeline fails (#17)."""
    m.start()
    [program_id] = m.new_programs()
    events = Events(m.args.port)
    violations = []
    if fault == "none":
        m.start_recording(program_id, preFilters=["fail"])
        if not events.wait("recording.failed"):
            violations.append("no recording.failed")
        time.sleep(0.5)
    else:
        with m.fault(fault, m.saved()) as injection:
            m.start_recording(program_id, preFilters=["fail"])
            events.wait("recording.failed", "recording.record-broken", timeout=5)
            time.sleep(0.5)
            failed = events.of("recording.failed")
        injection.require()
        if failed:
            violations.append("recording.failed although nothing is saved")
    m.kill()
    m.start()
    violations += check_consistency(m, program_id) + m.broken_files()
    if fault == "none":
        schedule = m.history().get(program_id)
        if not schedule or schedule["state"] != "failed" or not schedule.get("failureReason"):
            violations.append("the failure and its reason are not saved")
    return violations


@scenario("rescheduling")
def rescheduling(m, _):
    """A schedule which needs rescheduling must return to the queue (#12)."""
    m.start()
    [program_id] = m.new_programs()
    m.start_recording(program_id, preFilters=["retry"])
    wait_for(
        lambda: m.schedules().get(program_id, {}).get("state") == "rescheduling",
        message="not rescheduling",
    )
    # The EPG job at startup reports the same start time again.
    m.kill()
    m.start()
    time.sleep(1)
    schedule = m.schedules().get(program_id)
    if not schedule:
        return ["the schedule is lost"]
    if schedule["state"] != "scheduled":
        return [f"still {schedule['state']} after the EPG update"]
    return []


@scenario("sse-reconnect")
def sse_reconnect(m, _):
    """A client which was disconnected can get the current state from the API."""
    m.start()
    [program_id] = m.new_programs()
    events = Events(m.args.port)
    recording_of(m, program_id)
    events.close()
    m.request("DELETE", f"/api/recording/recorders/{program_id}")
    wait_for(lambda: not m.recorders(), message="the recorder remains")
    violations = []
    for restarted in (False, True):
        if restarted:
            m.restart()
        states = [r["recording"]["status"] for r in m.records_of(program_id)]
        if states != ["finished"] or m.recorders():
            violations.append(f"restarted={restarted}: records {states}")
    return violations


# records


def a_record(m):
    """A finished record with content."""
    for record in m.records().values():
        if record["recording"]["status"] == "finished" and m.content_path(record).exists():
            return record
    raise RuntimeError("the fixture has no finished record with content")


def removal(m, record, purge):
    query = "true" if purge else "false"
    return m.request("DELETE", f"/api/recording/records/{record['id']}?purge={query}")


@scenario("record-remove", ["eio", "enospc"])
def record_remove_fault(m, error):
    m.start()
    record = a_record(m)
    if not m.sqlite:
        fault = ("unlink", f"error={error.upper()}", [m.record_path(record["id"])])
    else:
        call = "fsync" if error == "eio" else "write"
        fault = (call, f"error={error.upper()}", m.database_files())
    with m.inject(*fault) as injection:
        status, body = removal(m, record, purge=False)
        listed = record["id"] in m.records()
    injection.require()
    violations = []
    if status == 200 and body["recordRemoved"]:
        violations.append("recordRemoved although the removal failed")
    if not listed:
        violations.append("the record is lost")
    status, body = removal(m, record, purge=False)
    if status != 200 or not body["recordRemoved"]:
        violations.append(f"the retry fails: {status}")
    return violations


@scenario("record-purge", ["content-eio", "record-eio"])
def record_purge_fault(m, variant):
    m.start()
    record = a_record(m)
    content_path = m.content_path(record)
    if variant.startswith("content"):
        fault = ("unlink", "error=EIO", [content_path])
    elif not m.sqlite:
        fault = ("unlink", "error=EIO", [m.record_path(record["id"])])
    else:
        fault = ("fsync", "error=EIO", m.database_files())
    with m.inject(*fault) as injection:
        status, body = removal(m, record, purge=True)
    injection.require()
    violations = []
    if status == 200 and body["recordRemoved"] and variant.startswith("record"):
        violations.append("recordRemoved although the removal failed")
    if content_path.exists() and not m.record_saved(record["id"]):
        violations.append("the content remains without its record")
    elif m.record_saved(record["id"]):
        status, body = removal(m, record, purge=True)
        if status != 200 or not body["recordRemoved"]:
            violations.append(f"the retry fails: {status}")
    return violations


@scenario("record-purge-kill", ["content", "record"])
def record_purge_kill(m, target):
    m.start()
    record = a_record(m)
    content_path = m.content_path(record)
    if target == "content":
        fault = ("unlink", "signal=SIGKILL", [content_path])
    elif not m.sqlite:
        fault = ("unlink", "signal=SIGKILL", [m.record_path(record["id"])])
    else:
        fault = ("write", "signal=SIGKILL", m.database_files())
    with m.inject(*fault):
        removal(m, record, purge=True)
        if not m.died():
            raise NotInjected(f"mirakc was not killed while removing the {target}")
    violations = []
    if content_path.exists() and not m.record_saved(record["id"]):
        violations.append("the content remains without its record")
    m.start()
    if record["id"] in m.records():
        status, body = removal(m, record, purge=True)
        if status != 200 or not body["recordRemoved"]:
            violations.append(f"the removal cannot be completed: {status}")
    return violations


@scenario("record-without-content")
def record_without_content(m, _):
    record = a_fixture_record(m)
    (m.root / "recording" / record["content_path"]).unlink()
    m.start()
    listed = m.records().get(record["id"])
    if not listed:
        return ["the record is not listed"]
    status, body = removal(m, listed, purge=True)
    if status != 200 or not body["recordRemoved"]:
        return [f"the record cannot be removed: {status}"]
    return []


@scenario("content-without-record")
def content_without_record(m, _):
    record = a_fixture_record(m)
    m.record_path(record["id"]).unlink()
    m.start()
    violations = []
    if record["id"] in m.records():
        violations.append("a record without its file is listed")
    if not (m.root / "recording" / record["content_path"]).exists():
        violations.append("the content is removed")
    return violations


def a_fixture_record(m):
    """A finished record with content, before mirakc starts."""
    for path in sorted((m.root / "records").glob("*.record.json")):
        try:
            record = json.loads(path.read_text())
        except ValueError:
            continue
        if record["recording_status"] == "Finished":
            if (m.root / "recording" / record["content_path"]).exists():
                return record
    raise RuntimeError("the fixture has no finished record with content")


def big_unhashed_record(m):
    """A record whose SHA-256 takes a while to be calculated at startup."""
    record = a_fixture_record(m)
    record.pop("content_sha256", None)
    m.record_path(record["id"]).write_text(json.dumps(record))
    with open(m.root / "recording" / record["content_path"], "r+b") as f:
        f.truncate(BIG_CONTENT)  # sparse
    return record


def is_open(pid, path):
    try:
        for fd in os.listdir(f"/proc/{pid}/fd"):
            try:
                if os.readlink(f"/proc/{pid}/fd/{fd}").startswith(str(path)):
                    return True
            except FileNotFoundError:
                pass
    except FileNotFoundError:
        pass
    return False


def sha256_of(m, record_id):
    record = m.records().get(record_id)
    return record and record["content"].get("sha256")


@scenario("sha256-remove")
def sha256_remove(m, _):
    """A record is removed while its SHA-256 is being calculated (#11)."""
    record = big_unhashed_record(m)
    content_path = m.root / "recording" / record["content_path"]
    m.start(settle=False)
    events = Events(m.args.port)
    wait_for(lambda: is_open(m.server.pid, content_path), message="no calculation")
    status, _ = m.request("DELETE", f"/api/recording/records/{record['id']}?purge=true")
    if status != 200 or not is_open(m.server.pid, content_path):
        raise RuntimeError(f"the record is not removed during the calculation: {status}")
    wait_for(lambda: not is_open(m.server.pid, content_path), timeout=120)
    time.sleep(1)
    violations = []
    if any(e["recordId"] == record["id"] for e in events.of("recording.record-broken")):
        violations.append("recording.record-broken for the removed record")
    if record["id"] in m.records() or m.record_saved(record["id"]):
        violations.append("the removed record is back")
    return violations


@scenario("sha256-save", list(FAULTS))
def sha256_save_fault(m, fault):
    record = big_unhashed_record(m)
    record_path = m.record_path(record["id"])
    content_path = m.root / "recording" / record["content_path"]
    m.start(settle=False)
    events = Events(m.args.port)
    wait_for(lambda: is_open(m.server.pid, content_path), message="no calculation")
    with m.fault(fault, m.saved(f"{record_path}.new")) as injection:
        if m.sqlite:
            # Other changes may be saved while the SHA-256 is calculated.
            wait_for(lambda: not is_open(m.server.pid, content_path), timeout=120)
        wait_for(lambda: injection.fired(), timeout=120, message="the record is not saved")
        time.sleep(1)
        calculated = events.of("recording.content-sha256-calculated")
        value = sha256_of(m, record["id"])
    violations = []
    if any(e["recordId"] == record["id"] for e in calculated):
        violations.append("content-sha256-calculated although the value is not saved")
    if value is not None:
        violations.append("the API returns a value which is not saved")
    m.restart(settle=False)
    wait_for(lambda: sha256_of(m, record["id"]), timeout=120,
             message="not calculated again after a restart")
    return violations + m.broken_files()


@scenario("sha256-kill")
def sha256_kill(m, _):
    record = big_unhashed_record(m)
    content_path = m.root / "recording" / record["content_path"]
    m.start(settle=False)
    wait_for(lambda: is_open(m.server.pid, content_path), message="no calculation")
    m.kill()
    try:
        if m.record_data(record["id"]) is None:
            return ["the record is lost"]
    except (ValueError, sqlite3.DatabaseError):
        return ["the record is broken"]
    m.start(settle=False)
    wait_for(lambda: sha256_of(m, record["id"]), timeout=120,
             message="not calculated again after a restart")
    return []


# EPG


def toggle_eit(m):
    flag = m.root / "use-updated-eit"
    if flag.exists():
        flag.unlink()
    else:
        flag.touch()


@scenario("epg-save", list(FAULTS), epg_update_secs=3)
def epg_save_fault(m, fault):
    m.start(settle=False)
    wait_for(lambda: b'Done job="update-schedules"' in m.server.log_path.read_bytes())
    time.sleep(0.5)
    previous = json.loads(m.epg_path.read_bytes())
    with m.fault(fault, [f"{m.epg_path}.new"]) as injection:
        toggle_eit(m)
        wait_for(lambda: injection.fired(), message="the EPG is not saved")
        time.sleep(0.5)
        saved = json.loads(m.epg_path.read_bytes())
        programs = m.get("/api/programs")
    violations = []
    if saved != previous:
        violations.append("the previous content is not kept")
    if not programs:
        violations.append("no program in memory")
    if b"Failed to save schedules" not in m.server.log_path.read_bytes():
        violations.append("no error log")
    m.restart(settle=False)
    wait_for(lambda: m.get("/api/programs"), message="no program after a restart")
    return violations + m.broken_files()


@scenario("epg-save-kill", KILL_POINTS, epg_update_secs=3)
def epg_save_kill(m, point):
    m.start(settle=False)
    wait_for(lambda: b'Done job="update-schedules"' in m.server.log_path.read_bytes())
    time.sleep(0.5)
    kill_while_saving(m, point, m.epg_path, lambda: toggle_eit(m))
    violations = m.broken_files()
    m.start(settle=False)
    wait_for(lambda: m.get("/api/programs"), message="no program after a restart")
    return violations


@scenario("eit-garbage", epg_update_secs=3)
def eit_garbage(m, _):
    m.start(settle=False)
    wait_for(lambda: b'Done job="update-schedules"' in m.server.log_path.read_bytes())
    before = set(m.schedules())
    for path in (m.root / "eit-updated").glob("*.jsonl"):
        data = path.read_bytes()
        path.write_bytes(data[: len(data) // 2] + b"\x00\xff garbage\n{\n[1]\n")
    jobs = m.server.log_path.read_bytes().count(b'job="update-schedules"')
    toggle_eit(m)
    wait_for(lambda: m.server.log_path.read_bytes().count(b'job="update-schedules"') >= jobs + 4)
    violations = []
    if m.server.process.poll() is not None:
        return ["mirakc died"]
    if set(m.schedules()) != before:
        violations.append("schedules are lost")
    m.restart(settle=False)
    wait_for(lambda: m.get("/api/programs"), message="no program after a restart")
    if set(m.schedules()) != before:
        violations.append("schedules are lost by a restart")
    return violations + m.broken_files()


@scenario("corrupt-schedules")
def corrupt_schedules(m, _):
    """A schedules file which cannot be read must not be overwritten."""
    data = m.schedules_path.read_bytes()
    corrupted = data[: len(data) // 2]
    m.schedules_path.write_bytes(corrupted)
    m.start()
    violations = []
    message = b"Failed to import" if m.sqlite else b"Failed to load"
    if message not in m.server.log_path.read_bytes():
        violations.append("the failure to load is not logged")
    [program_id] = m.new_programs()
    m.request("POST", "/api/recording/schedules", {
        "programId": program_id, "options": {"contentPath": "faults.m2ts"}})
    kept = any(
        path.is_file() and path.read_bytes() == corrupted
        for path in m.schedules_path.parent.glob("schedules*")
    )
    if not kept:
        violations.append("the unreadable schedules are overwritten")
    return violations


# only for the database


def require_sqlite(m):
    if not m.sqlite:
        raise NotApplicable("only for a binary which saves to the database")


def a_saved_schedule(m):
    [program_id] = m.new_programs()
    status, _ = m.request("POST", "/api/recording/schedules", {
        "programId": program_id, "options": {"contentPath": "faults.m2ts"}})
    if status != 201:
        raise RuntimeError(f"cannot add a schedule: {status}")
    return program_id


@scenario("database/wal-left")
def database_wal_left(m, _):
    """Starts with a committed transaction which is only in the WAL."""
    require_sqlite(m)
    m.start()
    program_id = a_saved_schedule(m)
    before = set(m.schedules())
    m.kill()
    wal = m.database_path.with_name(m.database_path.name + "-wal")
    if not wal.exists() or wal.stat().st_size == 0:
        raise RuntimeError("no WAL is left")
    m.start()
    violations = m.broken_files()
    if program_id not in m.schedules() or set(m.schedules()) != before:
        violations.append("a committed change is lost")
    return violations


@scenario("database/checkpoint-kill", ["write", "sync"])
def database_checkpoint_kill(m, point):
    """Killed in the checkpoint at shutdown, which is what writes to the database file."""
    require_sqlite(m)
    m.start()
    a_saved_schedule(m)
    before = set(m.schedules())
    call = "write" if point == "write" else "fsync"
    with m.inject(call, "signal=SIGKILL", [m.database_path]):
        os.kill(m.server.pid, signal.SIGTERM)
        if not m.died():
            raise NotInjected("mirakc was not killed in a checkpoint")
    violations = m.broken_files()
    m.stop()
    m.start()
    if set(m.schedules()) != before:
        violations.append("a committed change is lost")
    return violations


@scenario("database/corrupt", ["header", "page"])
def database_corrupt(m, part):
    """A database which cannot be read must not be overwritten."""
    require_sqlite(m)
    m.start()
    a_saved_schedule(m)
    m.stop()
    data = bytearray(m.database_path.read_bytes())
    begin, end = (0, 100) if part == "header" else (4096, len(data))
    data[begin:end] = b"\xa5" * (end - begin)
    m.database_path.write_bytes(data)
    m.start()
    violations = []
    log = m.server.log_path.read_bytes()
    if b"ERROR" not in log:
        violations.append("no error log")
    [program_id] = m.new_programs()
    status, _ = m.request("POST", "/api/recording/schedules", {
        "programId": program_id, "options": {"contentPath": "faults-2.m2ts"}})
    if status is not None and status < 300:
        violations.append(f"{status} although the database is broken")
    m.stop()
    if m.database_path.read_bytes() != bytes(data):
        violations.append("the broken database is overwritten")
    return violations


# SQLite, a small example to show that the same way of injection works for it

SQLITE_WRITER = """
import sqlite3, sys
db = sqlite3.connect(sys.argv[1], isolation_level=None)
db.execute("PRAGMA journal_mode=WAL")
db.execute("PRAGMA synchronous=FULL")
print("ready", flush=True)
sys.stdin.readline()
try:
    db.execute("INSERT INTO schedules VALUES (2)")
    print("committed", flush=True)
except sqlite3.Error as err:
    print("error", err, flush=True)
"""


@scenario("sqlite-example", ["write-enospc", "fsync-eio", "kill-before-sync", "kill-after-commit"])
def sqlite_example(m, variant):
    path = m.workdir / "example.db"
    db = sqlite3.connect(path, isolation_level=None)
    db.execute("PRAGMA journal_mode=WAL")
    db.execute("CREATE TABLE schedules (id INTEGER PRIMARY KEY)")
    db.execute("INSERT INTO schedules VALUES (1)")
    db.close()
    writer = subprocess.Popen(
        [sys.executable, "-c", SQLITE_WRITER, str(path)],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
    )
    violations = []
    try:
        assert writer.stdout.readline() == "ready\n"
        paths = [path, f"{path}-wal"]
        log = m.workdir / "strace.log"
        if variant == "kill-after-commit":
            writer.stdin.write("\n")
            writer.stdin.flush()
            answer = writer.stdout.readline()
            writer.kill()
        else:
            call, what = {
                "write-enospc": ("write", "error=ENOSPC"),
                "fsync-eio": ("fsync", "error=EIO"),
                "kill-before-sync": ("fsync", "signal=SIGKILL"),
            }[variant]
            with Injection(writer.pid, log, call, what, paths) as injection:
                writer.stdin.write("\n")
                writer.stdin.flush()
                answer = writer.stdout.readline()
            injection.require()
    finally:
        writer.kill()
        writer.wait()
    db = sqlite3.connect(path)
    rows = [row[0] for row in db.execute("SELECT id FROM schedules ORDER BY id")]
    if db.execute("PRAGMA integrity_check").fetchone()[0] != "ok":
        violations.append("the database is broken")
    db.close()
    committed = answer == "committed\n"
    if committed and rows != [1, 2]:
        violations.append("a committed row is lost")
    if answer.startswith("error") and rows != [1]:
        violations.append(f"a failed commit is visible: {rows}")
    if rows not in ([1], [1, 2]):
        violations.append(f"unexpected rows: {rows}")
    return violations


# runner


def run_scenario(args, name, out):
    function, variant, options = SCENARIOS[name]
    workdir = Path(tempfile.mkdtemp(prefix="mirakc-faults-", dir=args.workdir))
    m = None
    started = time.monotonic()
    try:
        m = Mirakc(args, workdir, options)
        violations = function(m, variant)
        verdict = "violation" if violations else "ok"
        details = violations
    except NotApplicable as err:
        verdict = "not-applicable"
        details = [str(err)]
    except Exception as err:
        verdict = "error"
        details = [f"{type(err).__name__}: {err}"]
        if args.verbose:
            traceback.print_exc()
    finally:
        if m:
            m.stop()
    if verdict in ("violation", "error"):
        log = workdir / "mirakc.log"
        if log.exists():
            shutil.copy(log, out / f"{name.replace('/', '_')}.log")
    shutil.rmtree(workdir, ignore_errors=True)
    return {
        "scenario": name, "verdict": verdict, "details": details,
        "seconds": round(time.monotonic() - started, 1),
    }


def write_summary(path, env, results):
    labels = {
        "ok": "契約どおり", "violation": "契約違反", "error": "判定不能",
        "not-applicable": "対象外",
    }
    lines = [
        f"# {env['label']} ({env['env_name']})", "",
        f"- binary: {env['version']}",
        f"- started at: {env['started_at']}", "",
        " / ".join(
            f"{label} {sum(r['verdict'] == key for r in results)}" for key, label in labels.items()
        ),
        "", "| scenario | verdict | details |", "|----------|---------|---------|",
    ]
    for r in results:
        details = "; ".join(r["details"]).replace("|", "\\|").replace("\n", " ")
        lines.append(f"| {r['scenario']} | {labels[r['verdict']]} | {details} |")
    path.write_text("\n".join(lines) + "\n")


def parse_args(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", help="path to a mirakc binary")
    parser.add_argument("--label", help="e.g. A, A-prime or B")
    parser.add_argument("--env-name", default="x86_64")
    parser.add_argument("--out", help="default: bench/results/adhoc/<time>-faults-<label>-<env>")
    parser.add_argument(
        "--scenario", action="append", default=[],
        help="name or shell pattern, e.g. 'schedule/add/*'; can be repeated",
    )
    parser.add_argument("--list", action="store_true", help="list the scenarios and exit")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--timeout", type=float, default=30.0)
    parser.add_argument("--port", type=int, default=40772)
    parser.add_argument("--workdir")
    parser.add_argument("--verbose", action="store_true")
    run.add_storage_arguments(parser)
    args = parser.parse_args(argv)
    if not args.list and not (args.binary and args.label):
        parser.error("--binary and --label are required")
    if args.binary:
        args.binary = str(Path(args.binary).resolve())
    return args


def select(patterns):
    if not patterns:
        return list(SCENARIOS)
    names = [n for n in SCENARIOS if any(fnmatch.fnmatchcase(n, p) for p in patterns)]
    if not names:
        sys.exit(f"no scenario matches {patterns}")
    return names


def main():
    args = parse_args()
    names = select(args.scenario)
    if args.list:
        print("\n".join(names))
        return
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    default_out = (Path(__file__).resolve().parents[1] / "results" / "adhoc"
                   / f"{stamp}-faults-{args.label}-{args.env_name}")
    out = Path(args.out) if args.out else default_out
    out.mkdir(parents=True, exist_ok=True)
    version = run.command_output([args.binary, "--version"])
    env = {
        "label": args.label,
        "env_name": args.env_name,
        "version": version,
        "command": sys.argv,
        "started_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "kernel": os.uname().release,
        "strace": (run.command_output(["strace", "-V"]) or "").split("\n")[0],
        "seed": args.seed,
        "storage": args.storage,
        "sqlite": args.sqlite,
    }
    (out / "env.json").write_text(json.dumps(env, indent=2) + "\n")
    results = []
    with open(out / "results.jsonl", "w") as f:
        for number, name in enumerate(names, 1):
            result = run_scenario(args, name, out)
            results.append(result)
            f.write(json.dumps(result, ensure_ascii=False) + "\n")
            f.flush()
            print(f"[{number}/{len(names)}] {result['verdict']:9} {name} "
                  f"{'; '.join(result['details'])}", file=sys.stderr, flush=True)
            write_summary(out / "summary.md", env, results)
    print(out)
    verdicts = {r["verdict"] for r in results}
    sys.exit(2 if "error" in verdicts else 1 if "violation" in verdicts else 0)


if __name__ == "__main__":
    main()
