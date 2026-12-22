import unittest

import ts


def packets(start, end, tuner_id=1):
    return b"".join(ts.make_packet(tuner_id, seq, 1000 + seq) for seq in range(start, end))


def check(data, chunk_size=1000):
    checker = ts.Checker()
    for pos in range(0, len(data), chunk_size):
        checker.feed(data[pos : pos + chunk_size])
    return checker


class CheckerTest(unittest.TestCase):
    def test_intact_stream_in_chunks_of_any_size(self):
        data = packets(0, 100)
        for chunk_size in (1, 100, 188, 189, 4096, len(data)):
            checker = check(data, chunk_size)
            self.assertEqual(checker.packets, 100)
            self.assertEqual(checker.errors, 0)
            self.assertEqual(checker.truncated_bytes, 0)
            self.assertEqual((checker.first_time_ns, checker.last_time_ns), (1000, 1099))

    def test_incomplete_packets_at_both_ends(self):
        data = packets(0, 10)
        for head, tail in ((1, 1), (10, 40), (187, 187)):
            checker = check(data[head : len(data) - tail])
            self.assertEqual(checker.packets, 8)
            self.assertEqual(checker.errors, 0)
            self.assertEqual(checker.truncated_bytes, ts.PACKET_SIZE - tail)

    def test_lost_and_repeated_packets(self):
        checker = check(packets(0, 10) + packets(13, 20) + packets(19, 25))
        self.assertEqual(checker.lost_packets, 3)
        self.assertEqual(checker.repeated_packets, 1)

    def test_lost_bytes_in_the_middle(self):
        data = packets(0, 10)
        checker = check(data[:500] + data[600:])
        # The packet which lost its tail is followed by the next one too early.
        self.assertGreater(checker.errors, 0)
        self.assertEqual(checker.packets, 9)

    def test_extra_bytes(self):
        checker = check(packets(0, 5) + b"x" * 1000 + packets(5, 10))
        self.assertEqual(checker.garbage_bytes, 1000)
        self.assertEqual(checker.lost_packets, 0)

    def test_data_of_another_tuner(self):
        checker = check(packets(0, 5) + packets(5, 10, tuner_id=2))
        self.assertEqual(checker.tuner_changes, 1)


if __name__ == "__main__":
    unittest.main()
