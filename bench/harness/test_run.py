import tempfile
import unittest
from pathlib import Path

import run


class RunTest(unittest.TestCase):
    def test_percentile_is_nearest_rank(self):
        values = list(range(1, 101))
        self.assertEqual(run.percentile(values, 50), 50)
        self.assertEqual(run.percentile(values, 99), 99)
        self.assertEqual(run.percentile([3.0], 99), 3.0)

    def test_count_syscalls_skips_commands_and_other_files(self):
        root = Path("/fx")
        log = [
            '10 100.0 execve("/bin/mirakc", 0x1, 0x2) = 0',
            '10 100.1 clone3({flags=CLONE_VM}, 88) = 11',
            '11 100.2 openat(AT_FDCWD, "/fx/a", O_WRONLY) = 3</fx/a>',
            '11 100.3 write(3</fx/a>, ""..., 10) = 10',
            '11 100.4 write(4<socket:[1]>, ""..., 99) = 99',
            '11 100.5 pwrite64(3</fx/a>, ""..., 5, 0 <unfinished ...>',
            '11 100.6 <... pwrite64 resumed>) = 5',
            '11 100.7 fsync(3</fx/a>) = 0',
            '10 100.8 vfork() = 12',
            '12 100.9 execve("/bin/sh", 0x1, 0x2) = 0',
            '12 101.0 openat(AT_FDCWD, "/fx/b", O_RDONLY) = 3</fx/b>',
            '12 101.1 write(3</fx/b>, ""..., 7) = 7',
            '11 200.0 fsync(3</fx/a>) = 0',
        ]
        with tempfile.NamedTemporaryFile("w", delete=False) as f:
            f.write("\n".join(log) + "\n")
        self.addCleanup(Path(f.name).unlink)
        counts = run.count_syscalls(f.name, [("x", 100.0, 150.0, 1)], root)
        self.assertEqual(counts[0]["open"], 1)
        self.assertEqual(counts[0]["fsync"], 1)
        self.assertEqual(counts[0]["file_write_bytes"], 15)


if __name__ == "__main__":
    unittest.main()
