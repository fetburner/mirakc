"""A fake tuner which, unlike `paced_tuner.py`, loses packets when they are not read in time.

It makes the packets at the rate of the wall clock and keeps at most `--buffer` bytes which have
not been written, as a tuner device has a buffer of a limited size.  The reader finds what has been
dropped from the sequence numbers.
"""

import argparse
import os
import sys
import time
from collections import deque
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "harness"))
import ts  # noqa: E402


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rate", type=int, default=2_000_000, help="bytes per second")
    parser.add_argument("--buffer", type=int, default=2 * 1024 * 1024)
    args = parser.parse_args()

    tuner_id = (os.getpid() ^ time.time_ns()) & 0xFFFFFFFF
    out = sys.stdout.fileno()
    os.set_blocking(out, False)
    queue = deque()
    queued = 0
    seq = 0
    start = time.monotonic()
    try:
        while True:
            due = int((time.monotonic() - start) * args.rate / ts.PACKET_SIZE)
            if due > seq:
                now = time.time_ns()
                data = b"".join(ts.make_packet(tuner_id, s, now) for s in range(seq, due))
                seq = due
                if queued + len(data) <= args.buffer:
                    queue.append(memoryview(data))
                    queued += len(data)
            while queue:
                try:
                    written = os.write(out, queue[0])
                except BlockingIOError:
                    break
                queued -= written
                if written == len(queue[0]):
                    queue.popleft()
                else:
                    queue[0] = queue[0][written:]
            time.sleep(0.005)
    except BrokenPipeError:
        pass


if __name__ == "__main__":
    main()
