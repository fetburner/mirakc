"""Stands in for `mirakc-arib record-service`: <signal-dir> <sid>.

Says that the recording has started, drains the TS from the tuner, and writes messages for each
`chunk-<sid>.json` which `measure.py` or `faults.py` puts into <signal-dir>: a chunk message for
a point, or the messages as they are for a list.  With `TS_CHECK` set, it checks the TS of
`paced_tuner.py` and writes what it has found to `ts-<sid>.json`.
"""

import json
import os
import sys
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "harness"))
import ts  # noqa: E402

directory, sid = sys.argv[1], sys.argv[2]


def drain():
    checker = ts.Checker() if os.environ.get("TS_CHECK") else None
    reported = time.monotonic()
    while data := os.read(0, 65536):
        if checker:
            checker.feed(data)
            if time.monotonic() - reported > 0.5:
                reported = time.monotonic()
                path = os.path.join(directory, f"ts-{sid}.json")
                with open(path + ".tmp", "w") as f:
                    json.dump({"packets": checker.packets, "errors": checker.errors}, f)
                os.rename(path + ".tmp", path)
    os._exit(0)


threading.Thread(target=drain, daemon=True).start()
print(json.dumps({"type": "start"}), flush=True)
path = os.path.join(directory, f"chunk-{sid}.json")
while True:
    if os.path.exists(path):
        with open(path) as f:
            chunk = json.load(f)
        os.remove(path)
        if not isinstance(chunk, list):
            chunk = [{"type": "chunk", "data": {"chunk": chunk}}]
        for message in chunk:
            print(json.dumps(message), flush=True)
    time.sleep(0.02)
