"""Streams one tuner to several clients and measures mirakc: replay.py <mirakc> [options].

Each client is given as `RATE` (bytes per second which it reads at most), `full` or `stall`.
The first one stands for what must not lose data.  With `--record`, a recording of mirakc is
made in addition to them, and its file is checked.
"""

import argparse
import json
import shutil
import socket
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "harness"))
import run  # noqa: E402
import ts  # noqa: E402


class Client(threading.Thread):
    def __init__(self, port, path, mode, stop):
        super().__init__(daemon=True)
        self.mode = mode
        self.stop_event = stop
        self.checker = ts.Checker()
        self.bytes = 0
        self.sock = socket.socket()
        if mode != "full":
            # A small buffer, so that the queue in mirakc fills soon.
            self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 64 * 1024)
        self.sock.connect(("127.0.0.1", port))
        self.sock.sendall(f"GET {path} HTTP/1.0\r\nHost: localhost\r\n\r\n".encode())
        self.sock.settimeout(1)

    def run(self):
        head = b""
        while b"\r\n\r\n" not in head:
            head += self.sock.recv(1)
        assert head.startswith(b"HTTP/1.0 200"), head
        start = time.monotonic()
        while not self.stop_event.is_set():
            if self.mode == "stall":
                time.sleep(0.1)
                continue
            if self.mode != "full" and self.bytes > (time.monotonic() - start) * int(self.mode):
                time.sleep(0.01)
                continue
            try:
                data = self.sock.recv(65536)
            except TimeoutError:
                continue
            if not data:
                break
            self.bytes += len(data)
            self.checker.feed(data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary")
    parser.add_argument("clients", nargs="+")
    parser.add_argument("--rate", type=int, default=2_000_000)
    parser.add_argument("--seconds", type=int, default=90)
    parser.add_argument("--port", type=int, default=40985)
    parser.add_argument("--label", default="")
    parser.add_argument("--samples", action="store_true", help="print each second")
    parser.add_argument("--record", action="store_true", help="record a program at the same time")
    parser.add_argument("--filtered", action="store_true",
                        help="stream a service, which goes through a filter (`cat`)")
    options = parser.parse_args()

    work = Path(tempfile.mkdtemp())
    root = work / "root"
    args = run.parse_args(["--binary", options.binary, "--label", "r", "--out", str(work / "out"),
                           "--schedules", "0", "--records", "0", "--port", str(options.port),
                           "--base-time", str(int(time.time() // 60) * 60000)])
    run.prepare(args, root)
    config = json.loads((root / "config.yml").read_text())
    command = f"{sys.executable} {HERE / 'tuner.py'} --rate={options.rate}"
    config["tuners"] = [{"name": "replay", "types": ["GR", "BS", "CS"], "command": command,
                         "decoded": True}]
    # Nothing else must take the tuner.
    config["onair-program-trackers"] = {}
    for job in ["scan-services", "sync-clocks", "update-schedules"]:
        config.setdefault("jobs", {}).setdefault(job, {})["disabled"] = True
    (root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
    channel = config["channels"][0]
    path = f"/api/channels/{channel['type']}/{channel['channel']}/stream?decode=0"

    server = run.Server(args, root, args.port)
    stop = threading.Event()
    try:
        server.wait_until(lambda: server.request("GET", "/api/version")[0] == 200, 60)
        time.sleep(2)
        if options.filtered:
            services = json.loads(server.request("GET", "/api/services")[1])
            service = next(s for s in services if s["serviceId"] == channel["services"][0])
            path = f"/api/services/{service['id']}/stream?decode=0"
        idle = run.process_stats(server.pid)
        if options.record:
            program = None

            def find_program():
                nonlocal program
                now = time.time() * 1000
                status, body = server.request("GET", "/api/programs")
                sids = channel["services"]
                program = next(
                    (p for p in json.loads(body) if p["serviceId"] in sids and p["startAt"] <= now
                     and p["startAt"] + p["duration"] > now + (options.seconds + 30) * 1000), None)
                return program is not None
            server.wait_until(find_program, 60)
            status, body = server.request("POST", "/api/recording/recorders", {
                "programId": program["id"], "options": {"contentPath": "replay.m2ts"}})
            assert status == 201, (status, body)
            time.sleep(1)
        clients = [Client(args.port, path, mode, stop) for mode in options.clients]
        for client in clients:
            client.start()
        samples = []
        previous = run.process_stats(server.pid)
        previous_bytes = [0] * len(clients)
        for _ in range(options.seconds):
            time.sleep(1)
            stats = run.process_stats(server.pid)
            received = [c.bytes for c in clients]
            samples.append({
                "cpu_ms": stats["cpu_ms"] - previous["cpu_ms"],
                "pss": stats["pss"],
                "bytes": [a - b for a, b in zip(received, previous_bytes)],
                "lost": clients[0].checker.lost_packets,
            })
            previous, previous_bytes = stats, received
        recorded = None
        if options.record:
            status, body = server.request("DELETE", f"/api/recording/recorders/{program['id']}")
            assert status == 200, (status, body)
            time.sleep(2)
            recorded = ts.Checker()
            with open(root / "recording" / "replay.m2ts", "rb") as f:
                while data := f.read(1 << 20):
                    recorded.feed(data)
        stop.set()
        for client in clients:
            client.join(5)
        half = samples[len(samples) // 2:]
        first = clients[0].checker
        print(json.dumps({
            **({"recorded_packets": recorded.packets,
                "recorded_lost_packets": recorded.lost_packets,
                "recorded_other_errors": recorded.errors - recorded.lost_packets}
               if recorded else {}),
            "label": options.label,
            "clients": options.clients,
            "first_packets": first.packets,
            "first_lost_packets": first.lost_packets,
            "first_other_errors": first.errors - first.lost_packets,
            "first_bytes_per_s_last_half": round(
                sum(s["bytes"][0] for s in half) / len(half)),
            "cpu_percent_last_half": round(sum(s["cpu_ms"] for s in half) / len(half) / 10, 1),
            "idle_pss_mib": round(idle["pss"] / 2**20, 1),
            "max_pss_mib": round(max(s["pss"] for s in samples) / 2**20, 1),
        }), flush=True)
        if options.samples:
            for n, s in enumerate(samples):
                print(n, s["cpu_ms"], s["pss"] >> 20, [b // 1000 for b in s["bytes"]], s["lost"])
    finally:
        stop.set()
        server.stop()
        shutil.rmtree(work)


if __name__ == "__main__":
    main()
