#!/usr/bin/env python3
"""Checks `export_records.py` with the current main (A') and B, and times it (#118).

    check.py <b> <main>

One JSON object for each result is written to the standard output.  Linux only.
"""

import argparse
import json
import shutil
import signal
import sqlite3
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "harness"), str(HERE.parents[1] / "fixtures")]

import generate  # noqa: E402
import run  # noqa: E402

EXPORT = HERE / "export_records.py"


def emit(scenario, **values):
    print(json.dumps({"scenario": scenario, **values}), flush=True)


def records_api(binary, root, port):
    server_args = argparse.Namespace(binary=binary, memory_limit=None, epg_fresh=True)
    server = run.Server(server_args, root, port)
    try:
        server.wait_until(lambda: server.request("GET", "/api/version")[0] == 200, 60)

        def records():
            status, body = server.request("GET", "/api/recording/records")
            assert status == 200, status
            return {r["id"]: r for r in json.loads(body)}

        # The import and the first listing may take a while.
        previous = records()
        for _ in range(100):
            time.sleep(0.5)
            current = records()
            if current == previous:
                return server, current
            previous = current
        raise RuntimeError("the records don't settle")
    except BaseException:
        server.stop()
        raise


def load_files(directory):
    records = {}
    for path in directory.glob("*.record.json"):
        try:
            records[path.name.removesuffix(".record.json")] = json.loads(path.read_bytes())
        except json.JSONDecodeError:
            pass
    return records


def export(database, directory):
    begin = time.perf_counter()
    subprocess.run([sys.executable, "-I", str(EXPORT), str(database), str(directory)],
                   check=True, capture_output=True)
    return time.perf_counter() - begin


def check(args, work, count):
    root = work / str(count) / "fixture"
    argv = ["--out", str(root), "--base-time", str(args.base_time), "--port", str(args.port),
            "--records", str(count), "--schedules", "10"]
    expected = generate.generate(generate.parse_args(argv))["expected"]
    # The harness removes the JSON files after the import, but mirakc leaves them.
    originals = work / str(count) / "originals"
    shutil.copytree(root / "records", originals)
    run.import_fixture(
        argparse.Namespace(binary=args.b, port=args.port, timeout=120), root, expected)
    shutil.copytree(originals, root / "records", dirs_exist_ok=True)
    database = root / "recording" / "mirakc.sqlite3"

    server, before = records_api(args.b, root, args.port)
    try:
        removed = sorted(before)[0]
        status, _ = server.request("DELETE", f"/api/recording/records/{removed}")
        assert status == 200, status
        status, body = server.request("GET", "/api/recording/records")
        listed = {r["id"]: r for r in json.loads(body)}
        emit("stale", records=count, listed=len(listed), removed_still_on_disk=(
            root / "records" / f"{removed}.record.json").exists())
    finally:
        server.stop()

    exported = work / str(count) / "exported"
    times = []
    for i in range(3):
        shutil.rmtree(exported, ignore_errors=True)
        times.append(export(database, exported))
    source, output = load_files(originals), load_files(exported)
    conn = sqlite3.connect(database)
    ids = {r[0] for r in conn.execute("SELECT id FROM records")}
    conn.close()
    emit("export", records=count, exported=len(output), in_database=len(ids),
         same_as_original=sum(output[i] == source.get(i) for i in output),
         differing_fields=sorted({k for i in output if output[i] != source.get(i)
                                  for k in set(output[i]) | set(source.get(i, {}))
                                  if output[i].get(k) != source.get(i, {}).get(k)}),
         has_removed=removed in output, seconds=round(statistics.median(times), 2))

    # A downgrade: the current main reads the exported files.
    downgraded = work / str(count) / "downgraded"
    shutil.copytree(root, downgraded, symlinks=True,
                    ignore=shutil.ignore_patterns("mirakc.sqlite3*", "records"))
    shutil.copytree(exported, downgraded / "records")
    config = (downgraded / "config.yml").read_text().replace(str(root), str(downgraded))
    (downgraded / "config.yml").write_text(config)
    server, after = records_api(args.main, downgraded, args.port)
    server.stop()
    different = [i for i in listed if after.get(i) != listed[i]]
    emit("downgrade", records=count, b=len(listed), main=len(after), different=len(different),
         only_main=len(set(after) - set(listed)),
         fields=sorted({k for i in different[:50] for k in listed[i]
                        if after.get(i, {}).get(k) != listed[i][k]}))

    # An export which is killed leaves no directory.
    for delay in (0.05, 0.2, 0.5):
        target = work / str(count) / f"killed-{delay}"
        process = subprocess.Popen([sys.executable, "-I", str(EXPORT), str(database), str(target)],
                                   stderr=subprocess.DEVNULL)
        time.sleep(delay)
        process.send_signal(signal.SIGKILL)
        process.wait()
        emit("killed", records=count, after_s=delay, code=process.returncode,
             directory=target.exists(),
             partial=len(list(target.parent.glob(f"{target.name}.tmp-*"))))
        if not target.exists():
            export(database, target)  # It can be run again.
            emit("rerun", records=count, after_s=delay,
                 exported=len(list(target.glob("*.record.json"))))

    # What an external reader needs to search the records by name.
    def files():
        return sum("討論" in (r["program"].get("name") or "")
                   for r in load_files(exported).values())

    def database_rows():
        reader = sqlite3.connect(f"file:{database}?mode=ro", uri=True)
        found = sum("討論" in (json.loads(r[0])["program"].get("name") or "")
                    for r in reader.execute("SELECT data FROM records"))
        reader.close()
        return found

    server, _ = records_api(args.b, root, args.port)
    try:
        def api():
            _, body = server.request("GET", "/api/recording/records")
            return sum("討論" in (r["program"].get("name") or "") for r in json.loads(body))

        for name, search in (("files", files), ("sql", database_rows), ("api", api)):
            times, found = [], 0
            for _ in range(5):
                begin = time.perf_counter()
                found = search()
                times.append((time.perf_counter() - begin) * 1000)
            emit("search", records=count, method=name, found=found,
                 median_ms=round(statistics.median(times), 1))
    finally:
        server.stop()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("b", type=Path)
    parser.add_argument("main", type=Path)
    parser.add_argument("--port", type=int, default=41300)
    args = parser.parse_args()
    args.b, args.main = str(args.b.resolve()), str(args.main.resolve())
    args.base_time = run.current_minute()
    with tempfile.TemporaryDirectory(prefix="mirakc-118-") as work:
        for count in (1000, 10000):
            check(args, Path(work), count)


if __name__ == "__main__":
    main()
