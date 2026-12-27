"""Kills a timeshift recorder or makes its writes fail while it saves: faults.py <mirakc> [options].

The same messages are given to a recorder which stores its data in a JSON file (the current one)
or in SQLite (the PoC).  The records after a restart must be those at the last or the second last
chunk which has been sent, as records are saved only when a chunk starts.  Needs strace and the
permission to attach to a process.
"""

import argparse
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

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "harness"))
import inject  # noqa: E402
import run  # noqa: E402

CHUNK_SIZE = 8192 * 188
NUM_CHUNKS = 9  # The ring keeps 8 points, so records expire and are cropped.
BASE_MS = 1_700_000_000_000
# A new program starts every this number of chunks.
CHUNKS_PER_RECORD = 3


class Recorder:
    def __init__(self, options, storage):
        self.storage = storage
        self.work = Path(tempfile.mkdtemp())
        self.root = self.work / "root"
        self.args = run.parse_args(
            ["--binary", options.binary, "--label", "f", "--out", str(self.work / "out"),
             "--schedules", "0", "--records", "0", "--port", str(options.port),
             "--base-time", str(int(time.time() // 60) * 60000)])
        run.prepare(self.args, self.root)
        self.config = json.loads((self.root / "config.yml").read_text())
        self.channel = self.config["channels"][0]
        self.sid = self.channel["services"][0]
        self.data_file = self.root / f"timeshift.{storage}"
        self.data_file.touch()
        self.server = None
        self.starts = 0
        # The service's ID is known only to a running server.
        server = run.Server(self.args, self.root, self.args.port)
        try:
            def listed():
                status, body = server.request("GET", "/api/services")
                return status == 200 and any(s["serviceId"] == self.sid for s in json.loads(body))
            server.wait_until(listed, 60)
            services = json.loads(server.request("GET", "/api/services")[1])
            self.service = next(s for s in services if s["serviceId"] == self.sid)
        finally:
            server.stop()
        ts_file = self.root / "timeshift.m2ts"
        with open(ts_file, "wb") as f:
            f.truncate(CHUNK_SIZE * NUM_CHUNKS)
        self.config["tuners"] = [
            dict(self.config["tuners"][0], name=f"fake-{n}") for n in range(3)]
        self.config["timeshift"] = {"recorders": {"rec0": {
            "service-id": self.service["id"], "ts-file": str(ts_file),
            "data-file": str(self.data_file), "chunk-size": CHUNK_SIZE, "num-chunks": NUM_CHUNKS,
            "num-reserves": 1,
            "uses": {"tuner": "fake-0", "channel-type": self.channel["type"],
                     "channel": self.channel["channel"]},
        }}}

    def start(self):
        # A new directory each time, so that a process of a killed server takes no message.
        self.starts += 1
        self.signals = self.work / f"signals-{self.starts}"
        self.signals.mkdir()
        self.config["timeshift"]["command"] = (
            f"python3 {HERE / 'fake_record_service.py'} {self.signals} {{{{{{sid}}}}}}")
        (self.root / "config.yml").write_text(json.dumps(self.config, indent=2) + "\n")
        self.server = run.Server(self.args, self.root, self.args.port)

        def recording():
            status, body = self.server.request("GET", "/api/timeshift")
            return status == 200 and all(r["recording"] for r in json.loads(body))
        try:
            self.server.wait_until(recording, 60)
        except (RuntimeError, TimeoutError):
            print(self.log()[-3000:], file=sys.stderr)
            raise

    def stop(self):
        self.server.stop()

    def close(self):
        if self.server is not None and self.server.process.poll() is None:
            self.server.stop()
        shutil.rmtree(self.work)

    def log(self):
        return self.server.log_path.read_text(errors="replace")

    def send(self, messages, wait=0.15):
        path = self.signals / f"chunk-{self.sid}.json"
        tmp = path.with_suffix(".tmp")
        tmp.write_text(json.dumps(messages))
        os.rename(tmp, path)
        deadline = time.monotonic() + 30
        while wait and path.exists():
            assert time.monotonic() < deadline, "the message is not taken"
            time.sleep(0.005)
        time.sleep(wait)

    def chunk(self, k):
        return [{"type": "chunk", "data": {"chunk": point(k)}}]

    def events(self, k):
        nid = self.service["networkId"]

        def message(kind, program):
            return {"type": kind, "data": {
                "originalNetworkId": nid, "transportStreamId": nid, "serviceId": self.sid,
                "event": {"eventId": program + 1, "startTime": BASE_MS, "duration": 60000,
                          "scrambled": False, "descriptors": []},
                "record": point(k)}}
        program = k // CHUNKS_PER_RECORD
        if k % CHUNKS_PER_RECORD:
            return [message("event-update", program)]
        ended = [message("event-end", program - 1)] if k else []
        return ended + [message("event-start", program)]

    def step(self, k, wait=0.15):
        self.send(self.chunk(k), wait)
        saved = self.records()
        self.send(self.events(k), wait)
        return saved

    def records(self):
        status, body = self.server.request("GET", "/api/timeshift/rec0/records")
        assert status == 200, (status, body)
        return [{k: v for k, v in r.items() if k != "recording"} for r in json.loads(body)]

    def stored(self):
        """The records and the points in the data file, read while the server is stopped."""
        if self.storage == "json":
            data = json.loads(self.data_file.read_text())
            return (sorted((r["id"], r["start"]["pos"], r["end"]["pos"])
                           for r in data["records"].values()),
                    [(p["timestamp"], p["pos"]) for p in data["points"]])
        db = sqlite3.connect(self.data_file)
        assert db.execute("PRAGMA integrity_check").fetchone() == ("ok",)
        records = db.execute("SELECT id, start_pos, end_pos FROM records ORDER BY id").fetchall()
        points = db.execute("SELECT ts, pos FROM points ORDER BY ts").fetchall()
        db.close()
        return records, points


def point(k):
    return {"timestamp": BASE_MS + k * 1000, "pos": k % NUM_CHUNKS * CHUNK_SIZE}


def reference(options, storage, steps):
    """The records at each chunk and after all the events, without faults."""
    recorder = Recorder(options, storage)
    try:
        recorder.start()
        saved = [recorder.step(k) for k in range(steps)]
        last = recorder.records()
        recorder.stop()
        return saved, last, recorder.stored()
    finally:
        recorder.close()


def kill(options, storage, saved, rng, how):
    """Kills the server while it saves the chunk `m`."""
    recorder = Recorder(options, storage)
    m = rng.randrange(4, len(saved) - 3)
    try:
        recorder.start()
        for k in range(m):
            recorder.step(k)
        if how == "random":
            recorder.send(recorder.chunk(m), wait=0)
            time.sleep(rng.uniform(0, 0.08))
            os.kill(recorder.server.pid, signal.SIGKILL)
        else:
            paths = [str(recorder.data_file) + s for s in ["", "-wal", "-shm", ".new"]]
            with inject.Injection(recorder.server.pid, recorder.work / "strace.log",
                                  how, "signal=SIGKILL", paths):
                recorder.send(recorder.chunk(m), wait=0)
                recorder.server.process.wait(timeout=30)
        recorder.server.process.wait(timeout=30)
        recorder.server.log.close()
        recorder.start()
        records = recorder.records()
        found = next((j for j in (m, m - 1) if records == saved[j]), None)
        assert found is not None, (how, m, records, saved[m - 1], saved[m])
        # It goes on, and another restart finds what has been saved after this one.
        after = [recorder.step(k) for k in range(m + 1, m + 4)]
        recorder.stop()
        recorder.start()
        assert recorder.records() == after[-1], (how, m, recorder.records(), after[-1])
        recorder.stop()
        recorder.stored()
        return "new" if found == m else "old"
    finally:
        recorder.close()


def fail(options, storage, saved, last, call, error):
    """Fails the writes while three chunks are saved, and then lets them succeed."""
    recorder = Recorder(options, storage)
    steps = len(saved)
    begin = steps // 2
    try:
        recorder.start()
        for k in range(begin):
            recorder.step(k)
        paths = [str(recorder.data_file) + s for s in ["", "-wal", "-shm", ".new"]]
        api_differences = 0
        with inject.Injection(recorder.server.pid, recorder.work / "strace.log",
                              call, f"error={error}", paths):
            for k in range(begin, begin + 3):
                api_differences += recorder.step(k, wait=0.6) != saved[k]
        errors = sum("Failed to save records" in line or "was lost" in line
                     for line in recorder.log().splitlines())
        for k in range(begin + 3, steps):
            recorder.step(k)
        assert recorder.records() == last, (recorder.records(), last)
        recorder.stop()
        stored = recorder.stored()
        recorder.start()
        restarted = recorder.records()
        assert restarted == saved[-1], (restarted, saved[-1])
        recorder.stop()
        return {"errors": errors, "api_differences": api_differences, "stored": stored}
    finally:
        recorder.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary")
    parser.add_argument("--port", type=int, default=40984)
    parser.add_argument("--steps", type=int, default=21)
    parser.add_argument("--kills", type=int, default=10, help="for each way to kill")
    parser.add_argument("--seed", type=int, default=84)
    parser.add_argument("--storage", action="append", choices=["json", "sqlite3"],
                        help="only the faults of this one, can be repeated")
    options = parser.parse_args()

    references = {}
    for storage in ["json", "sqlite3"]:
        references[storage] = reference(options, storage, options.steps)
    assert references["json"] == references["sqlite3"], "the two differ without faults"
    saved, last, stored = references["json"]
    print(json.dumps({"reference": "same", "records": len(last), "points": len(stored[1])}),
          flush=True)

    for storage in options.storage or ["json", "sqlite3"]:
        for how in ["random", "write", "fsync"]:
            rng = random.Random(options.seed)
            results = [kill(options, storage, saved, rng, how) for _ in range(options.kills)]
            print(json.dumps({"storage": storage, "kill": how, "trials": len(results),
                              "old": results.count("old"), "new": results.count("new")}),
                  flush=True)
        for call, error in [("write", "ENOSPC"), ("write", "EIO"), ("fsync", "EIO")]:
            result = fail(options, storage, saved, last, call, error)
            assert result.pop("stored") == stored, (storage, call, error)
            print(json.dumps({"storage": storage, "fail": call, "error": error, **result}),
                  flush=True)


if __name__ == "__main__":
    main()
