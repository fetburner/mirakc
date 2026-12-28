"""Measures timeshift recorders which have many records: measure.py <mirakc> [options].

The same as `bench/results/84/measure.py`, but lists the records 200 times for the p99.
"""

import argparse
import json
import os
import random
import shutil
import sqlite3
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "harness"))
FAKE_SERVICE = HERE.parent / "84" / "fake_record_service.py"
sys.path.insert(0, str(HERE.parents[1] / "fixtures"))
import generate  # noqa: E402
import run  # noqa: E402

CHUNK_SIZE = 8192 * 188
RECORD_MS = 30 * 60 * 1000


def make_data(rng, service, records, chunks_per_record, max_chunks, now_ms):
    """The data file of one recorder, in the format which mirakc writes."""
    num_points = records * chunks_per_record
    file_size = CHUNK_SIZE * (max_chunks + 1)
    base = now_ms - (records + 1) * RECORD_MS
    events = generate.make_events(rng, base - RECORD_MS, base + records * 4 * RECORD_MS, 1)
    data_records = {}
    for i in range(records):
        event = events[i]
        extended = generate.extended_event(rng, event) if rng.random() < 0.6 else None
        program = generate.epg_program(service, event, extended)
        program["start_at"] = base + i * RECORD_MS
        program["duration"] = RECORD_MS
        start = {"timestamp": base + i * RECORD_MS, "pos": i * chunks_per_record * CHUNK_SIZE}
        end = {"timestamp": base + (i + 1) * RECORD_MS,
               "pos": (i + 1) * chunks_per_record * CHUNK_SIZE % file_size}
        record_id = start["timestamp"] // 1000
        data_records[str(record_id)] = {"id": record_id, "program": program, "start": start, "end": end}
    step = RECORD_MS // chunks_per_record
    points = [{"timestamp": base + k * step, "pos": k * CHUNK_SIZE} for k in range(num_points)]
    return data_records, points


def write_database(path, recorder, meta, records, points):
    """The same data in the database of the PoC, see `timeshift/store.rs`."""
    db = sqlite3.connect(path)
    db.executescript("""
        PRAGMA journal_mode = WAL;
        CREATE TABLE IF NOT EXISTS meta (recorder TEXT NOT NULL, key TEXT NOT NULL,
            value TEXT NOT NULL, PRIMARY KEY (recorder, key)) STRICT;
        CREATE TABLE IF NOT EXISTS records (recorder TEXT NOT NULL, id INTEGER NOT NULL,
            start_ts INTEGER NOT NULL, start_pos INTEGER NOT NULL, end_ts INTEGER NOT NULL,
            end_pos INTEGER NOT NULL, program TEXT NOT NULL, PRIMARY KEY (recorder, id)) STRICT;
        CREATE TABLE IF NOT EXISTS points (recorder TEXT NOT NULL, ts INTEGER NOT NULL,
            pos INTEGER NOT NULL, PRIMARY KEY (recorder, ts)) STRICT, WITHOUT ROWID;
        PRAGMA user_version = 1;
    """)
    with db:
        db.executemany("INSERT INTO meta VALUES (?, ?, ?)",
                       [(recorder, k, v) for k, v in meta.items()])
        db.executemany(
            "INSERT INTO records VALUES (?, ?, ?, ?, ?, ?, ?)",
            [(recorder, r["id"], r["start"]["timestamp"], r["start"]["pos"],
              r["end"]["timestamp"], r["end"]["pos"],
              json.dumps(r["program"], ensure_ascii=False, separators=(",", ":")))
             for r in records.values()])
        db.executemany("INSERT INTO points VALUES (?, ?, ?)",
                       [(recorder, p["timestamp"], p["pos"]) for p in points])
    db.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary")
    parser.add_argument("--recorders", type=int, default=8)
    parser.add_argument("--records", type=int, default=220, help="per recorder")
    parser.add_argument("--chunks-per-record", type=int, default=30)
    parser.add_argument("--chunks", type=int, default=10, help="chunks written while measuring")
    parser.add_argument("--port", type=int, default=40984)
    parser.add_argument("--label", default="")
    parser.add_argument("--storage", choices=["json", "sqlite3"], default="json")
    parser.add_argument("--shared", action="store_true", help="one database for all")
    parser.add_argument("--ts", action="store_true",
                        help="stream 2 MB/s to each recorder and check it, instead of null packets")
    options = parser.parse_args()

    work = Path(tempfile.mkdtemp())
    root = work / "root"
    args = run.parse_args(["--binary", options.binary, "--label", "m", "--out", str(work / "out"),
                           "--schedules", "0", "--records", "0", "--port", str(options.port),
                           "--base-time", str(int(time.time() // 60) * 60000)])
    run.prepare(args, root)
    config = json.loads((root / "config.yml").read_text())
    signals = work / "signals"
    signals.mkdir()
    services = [(channel, sid) for channel in config["channels"] for sid in channel["services"]]
    services = services[:options.recorders]
    config["tuners"] = [
        dict(config["tuners"][0], name=f"fake-{n}") for n in range(options.recorders + 2)]
    if options.ts:
        os.environ["TS_CHECK"] = "1"
        for tuner in config["tuners"]:
            tuner["command"] = f"{sys.executable} {HERE.parents[1] / 'harness' / 'paced_tuner.py'}"
    config["timeshift"] = {
        "command": f"python3 {FAKE_SERVICE} {signals} {{{{{{sid}}}}}}",
        "recorders": {},
    }
    num_chunks = options.records * options.chunks_per_record + options.chunks + 10
    now_ms = int(time.time() * 1000)
    rng = random.Random(84)
    result = {"label": options.label, "recorders": len(services), "records": options.records,
              "chunks_per_record": options.chunks_per_record}
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")

    # The first start only collects the services, whose IDs and names the data files keep.
    server = run.Server(args, root, args.port)
    try:
        def listed():
            status, body = server.request("GET", "/api/services")
            found = {s["serviceId"] for s in json.loads(body)} if status == 200 else set()
            return all(sid in found for _, sid in services)
        server.wait_until(listed, 60)
        api_services = {s["serviceId"]: s for s in json.loads(server.request("GET", "/api/services")[1])}
    finally:
        server.stop()

    recorders = []
    for n, (channel, sid) in enumerate(services):
        listed_service = api_services[sid]
        name = f"rec{n}"
        ts_file = root / f"{name}.m2ts"
        with open(ts_file, "wb") as f:
            f.truncate(CHUNK_SIZE * num_chunks)
        data_file = root / f"{'shared' if options.shared else name}.{options.storage}"
        if options.shared:
            data_file.touch()
        config["timeshift"]["recorders"][name] = {
            "service-id": listed_service["id"], "ts-file": str(ts_file), "data-file": str(data_file),
            "chunk-size": CHUNK_SIZE, "num-chunks": num_chunks, "num-reserves": 1,
            "uses": {"tuner": f"fake-{n}", "channel-type": channel["type"],
                     "channel": channel["channel"]},
        }
        epg_service = {
            "id": listed_service["id"], "type": listed_service["type"],
            "logo_id": listed_service["logoId"],
            "remote_control_key_id": listed_service["remoteControlKeyId"],
            "name": listed_service["name"],
            "channel": {"name": channel["name"], "type": channel["type"],
                        "channel": channel["channel"], "extra_args": "",
                        "services": channel["services"], "excluded_services": []},
        }
        nid = listed_service["networkId"]
        service = {"nid": nid, "sid": sid, "tsid": nid}
        data_records, points = make_data(rng, service, options.records, options.chunks_per_record,
                                         num_chunks - 1, now_ms)
        if options.storage == "sqlite3":
            meta = {"service": json.dumps(epg_service, ensure_ascii=False),
                    "chunk_size": str(CHUNK_SIZE), "max_chunks": str(num_chunks - 1)}
            write_database(data_file, name, meta, data_records, points)
        else:
            data_file.write_text(json.dumps(
                {"service": epg_service, "chunk_size": CHUNK_SIZE, "max_chunks": num_chunks - 1,
                 "records": data_records, "points": points},
                ensure_ascii=False, separators=(",", ":")))
        recorders.append((name, sid, data_file))
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    result["data_file_bytes"] = os.path.getsize(recorders[0][2])

    server = run.Server(args, root, args.port)
    try:
        def recording():
            status, body = server.request("GET", "/api/timeshift")
            return status == 200 and sum(r["recording"] for r in json.loads(body)) == len(recorders)
        try:
            server.wait_until(recording, 120)
        except (RuntimeError, TimeoutError):
            print(server.log_path.read_text(errors="replace")[-3000:], file=sys.stderr)
            raise
        time.sleep(10)
        stats = run.process_stats(server.pid)
        result["idle_pss_mib"] = round(stats["pss"] / 2**20, 2)
        latencies = []
        for i in range(200):
            name = recorders[i % len(recorders)][0]
            start = time.monotonic()
            status, body = server.request("GET", f"/api/timeshift/{name}/records")
            latencies.append((time.monotonic() - start) * 1000)
            assert status == 200 and len(json.loads(body)) == options.records
        latencies.sort()
        result["records_p50_ms"] = round(latencies[100], 1)
        result["records_p99_ms"] = round(latencies[197], 1)
        result["records_max_ms"] = round(latencies[-1], 1)
        result["peak_rss_mib"] = round(run.process_stats(server.pid)["peak_rss"] / 2**20, 2)

        before = run.process_stats(server.pid)
        next_pos = options.records * options.chunks_per_record * CHUNK_SIZE
        for k in range(options.chunks):
            for name, sid, _ in recorders:
                chunk = {"timestamp": now_ms + k * 1000, "pos": next_pos + k * CHUNK_SIZE}
                (signals / f"chunk-{sid}.json.tmp").write_text(json.dumps(chunk))
                os.rename(signals / f"chunk-{sid}.json.tmp", signals / f"chunk-{sid}.json")
            time.sleep(1.0)
        time.sleep(2)
        after = run.process_stats(server.pid)
        saves = options.chunks * len(recorders)
        result["cpu_ms_per_chunk"] = round((after["cpu_ms"] - before["cpu_ms"]) / saves, 2)
        result["write_bytes_per_chunk"] = round(
            (after["logical_write_bytes"] - before["logical_write_bytes"]) / saves)
        if options.ts:
            found = [json.loads(p.read_text()) for p in signals.glob("ts-*.json")]
            assert len(found) == len(recorders)
            result["ts_packets"] = sum(f["packets"] for f in found)
            result["ts_errors"] = sum(f["errors"] for f in found)
        print(json.dumps(result, ensure_ascii=False), flush=True)
    finally:
        server.stop()
        shutil.rmtree(work)


if __name__ == "__main__":
    main()
