"""The identifiable TS stream of the recording scenario (issue #23) and its verification.

Each 188 byte packet carries the ID of the tuner process which made it, a sequence number and the
time when it was made, so that lost, repeated and truncated data can be found.
"""

import struct

PACKET_SIZE = 188
PID = 0x100
MAGIC = b"MKBENCH1"
# sync byte, PID, adaptation field control and continuity counter, magic, tuner ID, sequence
# number, UNIX time in nanoseconds.
HEADER = struct.Struct(">BHB8sIQQ")
PADDING = b"\xff" * (PACKET_SIZE - HEADER.size)


def make_packet(tuner_id, seq, time_ns):
    return HEADER.pack(0x47, PID, 0x10 | (seq & 0x0F), MAGIC, tuner_id, seq, time_ns) + PADDING


class Checker:
    """Verifies a stream which is given in chunks of any size.

    A stream may start in the middle of a packet, which is not counted as an error.
    """

    def __init__(self):
        self.packets = 0
        self.lost_packets = 0
        self.repeated_packets = 0
        self.garbage_bytes = 0
        self.tuner_changes = 0
        self.first_time_ns = None
        self.last_time_ns = None
        self._tuner_id = None
        self._seq = None
        self._buffer = bytearray()

    def feed(self, data):
        buffer = self._buffer
        buffer += data
        pos = 0
        while True:
            start = buffer.find(MAGIC, pos + 4)
            if start < 0:
                # Keep what may be the beginning of the next packet.
                keep = max(pos, len(buffer) - (PACKET_SIZE - 1))
                self._skip(keep - pos)
                pos = keep
                break
            start -= 4
            if start + PACKET_SIZE > len(buffer):
                self._skip(start - pos)
                pos = start
                break
            sync, pid, _, _, tuner_id, seq, time_ns = HEADER.unpack_from(buffer, start)
            if sync != 0x47 or pid != PID:
                self._skip(start + 5 - pos)
                pos = start + 5
                continue
            self._skip(start - pos)
            self._packet(tuner_id, seq, time_ns)
            pos = start + PACKET_SIZE
        del buffer[:pos]

    def _skip(self, size):
        # Bytes before the first packet are the rest of a packet which was sent before the start.
        if self.packets:
            self.garbage_bytes += size

    def _packet(self, tuner_id, seq, time_ns):
        if self._tuner_id is None:
            self.first_time_ns = time_ns
        elif tuner_id != self._tuner_id:
            self.tuner_changes += 1
        elif seq > self._seq + 1:
            self.lost_packets += seq - self._seq - 1
        elif seq <= self._seq:
            self.repeated_packets += 1
        self._tuner_id = tuner_id
        self._seq = seq
        self.last_time_ns = time_ns
        self.packets += 1

    @property
    def truncated_bytes(self):
        """Bytes of an incomplete packet at the end of the stream."""
        return len(self._buffer)

    @property
    def errors(self):
        return (
            self.lost_packets + self.repeated_packets + self.garbage_bytes + self.tuner_changes
        )
