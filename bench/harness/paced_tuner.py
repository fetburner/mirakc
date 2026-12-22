#!/usr/bin/env python3
"""A fake tuner which writes identifiable TS packets at a constant rate to STDOUT."""

import argparse
import os
import sys
import time

import ts

INTERVAL = 0.01


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rate", type=int, default=2_000_000, help="bytes per second")
    parser.add_argument(
        "--drop-every", type=int, default=0,
        help="drop every N-th packet, in order to check that the loss is detected",
    )
    args = parser.parse_args()

    tuner_id = (os.getpid() ^ time.time_ns()) & 0xFFFFFFFF
    per_interval = args.rate * INTERVAL / ts.PACKET_SIZE
    seq = 0
    due = 0.0
    next_time = time.monotonic()
    out = sys.stdout.fileno()
    try:
        while True:
            due += per_interval
            count = int(due)
            due -= count
            now = time.time_ns()
            chunk = []
            for _ in range(count):
                if not args.drop_every or (seq + 1) % args.drop_every:
                    chunk.append(ts.make_packet(tuner_id, seq, now))
                seq += 1
            data = memoryview(b"".join(chunk))
            while data:
                data = data[os.write(out, data):]
            next_time += INTERVAL
            delay = next_time - time.monotonic()
            if delay > 0:
                time.sleep(delay)
            else:
                # Don't send a burst after having been blocked.
                next_time = time.monotonic()
    except BrokenPipeError:
        pass


if __name__ == "__main__":
    main()
