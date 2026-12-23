#!/usr/bin/env python3
"""Measures the baseline, configuration A (29aabd9), on a real x86_64 machine (issue #25).

    sudo python3 bench/baseline.py

Root is needed to drop the page cache and to limit the memory with a cgroup.  mirakc is built as
the user who ran sudo.  Measurements which have a result are skipped, so the script can be run
again after a failure.  See bench/README.md.
"""

import argparse
import os
import platform
import pwd
import shutil
import socket
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
A_COMMIT = "29aabd99b58141c4cde1f32a3e9d47c71e42865d"
TOOLCHAIN = "1.100.1"
PORT = 40999  # not the default port, which a mirakc in service may use
# All the paths given to the harness are relative to ROOT, so that the results which are
# committed don't contain the name of the user.
WORK = Path("bench/.work")
RESULTS = Path("bench/results/25")
BINARY = WORK / "mirakc-A"
FIXTURE = ["--schedules", "1000", "--records", "10000"]


def die(message):
    sys.exit(f"error: {message}")


class User:
    """The user who ran sudo, who owns the repository and the Rust toolchain."""

    def __init__(self, name):
        entry = pwd.getpwnam(name)
        self.name, self.uid, self.gid, self.home = name, entry.pw_uid, entry.pw_gid, entry.pw_dir

    def run(self, argv, check=True, cwd=ROOT, **kwargs):
        env = dict(os.environ, HOME=self.home, USER=self.name, LOGNAME=self.name)
        env["PATH"] = f"{self.home}/.cargo/bin:{os.environ.get('PATH', os.defpath)}"
        return subprocess.run(
            argv, cwd=cwd, env=env, check=check, user=self.uid, group=self.gid,
            extra_groups=os.getgrouplist(self.name, self.gid), **kwargs,
        )


def output(argv):
    return subprocess.run(argv, cwd=ROOT, capture_output=True, text=True).stdout.strip()


def check_environment():
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        die("Linux on x86_64 is required")
    if sys.version_info < (3, 11):
        die("Python 3.11 or later is required")
    for tool in ("git", "strace", "findmnt"):
        if not shutil.which(tool):
            die(f"{tool} is not installed")
    with socket.socket() as s:
        # A previous measurement leaves closed connections on the port, which don't matter.
        s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        try:
            s.bind(("127.0.0.1", PORT))
        except OSError:
            die(f"port {PORT} is in use")

    sys.path.insert(0, str(ROOT / "bench" / "harness"))
    import run

    cgroup = run.Cgroup(256 * 1024 * 1024)
    error = cgroup.error
    cgroup.close()
    if error:
        die(f"cannot limit the memory with a cgroup: {error}")

    tmp = WORK / "tmp"
    filesystem = output(["findmnt", "-n", "-o", "FSTYPE,OPTIONS", "-T", str(tmp)])
    if filesystem.startswith(("tmpfs", "ramfs", "nfs", "cifs", "fuse")):
        die(f"the repository must be on a local disk, but it is on {filesystem}")
    if "nobarrier" in filesystem:
        print("warning: mounted with nobarrier, so the timings of writes cannot be compared")
    if output(["pgrep", "-x", "mirakc"]):
        print("warning: another mirakc is running.  Stop it for stable timings.")


def build(user):
    """Builds A in a worktree.  Returns the version of the compiler."""
    if not shutil.which("rustup", path=f"{user.home}/.cargo/bin:{os.environ.get('PATH')}"):
        die("rustup is required to build mirakc")
    user.run(["rustup", "toolchain", "install", TOOLCHAIN, "--profile", "minimal"])
    worktree = WORK / "A"
    if not (ROOT / worktree).exists():
        have = user.run(["git", "cat-file", "-e", f"{A_COMMIT}^{{commit}}"], check=False)
        if have.returncode:
            user.run(["git", "fetch", "origin", A_COMMIT])
        user.run(["git", "worktree", "add", "--detach", str(worktree), A_COMMIT])
    user.run(["cargo", f"+{TOOLCHAIN}", "build", "--locked", "--release"], cwd=ROOT / worktree)
    user.run(["cp", str(worktree / "target/release/mirakc"), str(BINARY)])
    rustc = user.run(["rustc", f"+{TOOLCHAIN}", "--version"], capture_output=True, text=True)
    return f"{rustc.stdout.strip()}, cargo build --locked --release"


def measurements():
    """(name of the environment, script, arguments)"""
    for suffix, limit in (("", []), ("-mem256m", ["--memory-limit", "256M"])):
        yield (f"x86_64{suffix}", "run.py",
               FIXTURE + limit + ["--cold", "--refresh-base-time"])
        yield f"x86_64-rec{suffix}", "recording.py", FIXTURE + limit
    # The requests are slow under strace, and a few are enough to count the system calls.
    yield ("x86_64-syscalls", "run.py", FIXTURE + [
        "--syscalls", "--runs", "1", "--startup-trials", "1", "--requests", "20", "--warmup", "0",
    ])


def is_done(env_name):
    for out in (ROOT / RESULTS).glob(f"*-A-{env_name}"):
        summary = out / "summary.md"
        if summary.exists():
            # recording.py appends the verdict after the figures.
            if "-rec" not in env_name or "## Recording integrity" in summary.read_text():
                return True
    return False


def harness(script, env_name, out, build_info, arguments):
    argv = [
        sys.executable, f"bench/harness/{script}", "--binary", str(BINARY), "--label", "A",
        "--env-name", env_name, "--out", str(out), "--port", str(PORT),
        "--workdir", str(WORK / "tmp"), "--build-info", build_info,
    ] + arguments
    print(f"\n== {env_name}: {datetime.now():%H:%M:%S}", flush=True)
    code = subprocess.run(argv, cwd=ROOT).returncode
    # recording.py exits with 1 if a recording is broken, which is a result too.
    if code not in (0, 1) or not (ROOT / out / "summary.md").exists():
        die(f"{script} failed with {code}, see {out}")


def measure(build_info):
    print("\n== a short check of the harness", flush=True)
    for script in ("run.py", "recording.py"):
        out = WORK / f"smoke-{script[:-3]}"
        shutil.rmtree(ROOT / out, ignore_errors=True)
        limit = ["--smoke", "--memory-limit", "256M"]
        if script == "run.py":
            limit += ["--cold", "--syscalls"]
        harness(script, "smoke", out, build_info, limit)

    failed = []
    for env_name, script, arguments in measurements():
        if is_done(env_name):
            print(f"\n== {env_name}: skipped, there is a result")
            continue
        stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        out = RESULTS / f"{stamp}-A-{env_name}"
        harness(script, env_name, out, build_info, arguments)
        summary = (ROOT / out / "summary.md").read_text()
        if "\nFAIL (" in summary:
            failed.append(env_name)
    if failed:
        print(f"\nwarning: recordings were broken in {', '.join(failed)}, see summary.md")


def main():
    argparse.ArgumentParser(description=__doc__.splitlines()[0]).parse_args()
    if os.geteuid() != 0 or os.environ.get("SUDO_USER") in (None, "root"):
        die("run `sudo python3 bench/baseline.py` from your own account")
    os.chdir(ROOT)
    user = User(os.environ["SUDO_USER"])
    user.run(["mkdir", "-p", str(WORK / "tmp"), str(RESULTS)])
    try:
        check_environment()
        measure(build(user))
    finally:
        # The harness ran as root.
        subprocess.run(["chown", "-R", f"{user.uid}:{user.gid}", str(ROOT / "bench")])
    print(f"""
Done.  Commit and push the results:

    git switch -c bench/issue-25-results
    git add {RESULTS} ':(exclude)*.log'
    git commit -m "bench: results of the baseline (#25)"
    git push -u origin bench/issue-25-results

env.json contains the CPU, memory, kernel and disks of this machine.""")


if __name__ == "__main__":
    main()
