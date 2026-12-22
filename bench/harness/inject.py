"""Makes system calls of a running process fail, or kills the process in them, with strace.

The same way works for any process, e.g. one which saves its data with SQLite.
"""

import os
import signal
import subprocess
import time
from pathlib import Path

CALLS = {
    "open": "openat",
    "write": "?write,?pwrite64,?writev,?pwritev",
    "fsync": "?fsync,?fdatasync",
    "rename": "?rename,?renameat,?renameat2",
    "unlink": "?unlink,?unlinkat",
}


class NotInjected(RuntimeError):
    pass


class Injection:
    """Injects `what` (e.g. `error=EIO` or `signal=SIGKILL`) into the calls of `call`.

    Only the calls on one of `paths` are affected if `paths` is not empty.
    """

    def __init__(self, pid, log_path, call, what, paths=()):
        self.pid = pid
        self.log_path = Path(log_path)
        calls = CALLS[call]
        self.argv = [
            "strace", "-f", "-qq", "-y", "-p", str(pid), "-o", str(self.log_path),
            "-e", f"trace={calls}", "-e", f"inject={calls}:{what}",
        ]
        for path in paths:
            self.argv += ["-P", str(path)]
        self.process = None

    def __enter__(self):
        self.process = subprocess.Popen(self.argv, stderr=subprocess.DEVNULL)
        deadline = time.monotonic() + 10
        while not self._attached():
            if self.process.poll() is not None or time.monotonic() > deadline:
                self.__exit__(None, None, None)
                raise RuntimeError("strace cannot attach (ptrace permission is needed)")
            time.sleep(0.01)
        return self

    def __exit__(self, *_):
        if self.process.poll() is None:
            self.process.send_signal(signal.SIGINT)
            try:
                self.process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()

    def _attached(self):
        try:
            tasks = os.listdir(f"/proc/{self.pid}/task")
        except FileNotFoundError:
            return False
        for task in tasks:
            try:
                status = Path(f"/proc/{self.pid}/task/{task}/status").read_text()
            except FileNotFoundError:
                continue
            if f"TracerPid:\t{self.process.pid}\n" not in status:
                return False
        return True

    def log(self):
        try:
            return self.log_path.read_text(errors="replace")
        except FileNotFoundError:
            return ""

    def fired(self):
        log = self.log()
        return "(INJECTED)" in log or "(DELAYED)" in log or "killed by SIGKILL" in log

    def require(self):
        """Fails the scenario if nothing has been injected, because it checked nothing then."""
        if not self.fired():
            raise NotInjected(f"nothing was injected: {' '.join(self.argv)}")
