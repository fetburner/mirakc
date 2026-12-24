#!/usr/bin/env python3
"""Measures the baseline, configuration A (29aabd9), on a real x86_64 machine (issue #25).

    sudo python3 bench/baseline.py

Root is needed to drop the page cache and to limit the memory with a cgroup.  mirakc is built as
the user who ran sudo.  Measurements which have a result are skipped, so the script can be run
again after a failure.  In a container, run it as root without sudo, and skip what the container
cannot do with `--skip-cold` and `--skip-memory-limit`.  See bench/README.md.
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


def add_skip_arguments(parser):
    parser.add_argument(
        "--skip-cold", action="store_true", help="don't drop the page cache",
    )
    parser.add_argument(
        "--skip-memory-limit", action="store_true",
        help="don't measure with the memory limited by a cgroup",
    )


def without_skipped(args, arguments):
    """`arguments` of the harness without what is skipped.  None if nothing is to be measured."""
    if args.skip_memory_limit and "--memory-limit" in arguments:
        return None
    return [a for a in arguments if not (args.skip_cold and a == "--cold")]


def find_user():
    """The user who ran sudo, or root if root runs the script directly, as in a container."""
    if os.geteuid() != 0:
        die(f"run `sudo python3 bench/{Path(sys.argv[0]).name}` from your own account")
    return User(os.environ.get("SUDO_USER") or "root")


def give_back(user):
    """The harness ran as root."""
    subprocess.run(["chown", "-R", f"{user.uid}:{user.gid}", str(ROOT / "bench")])


def check_environment(memory_limit=True, machines=("x86_64",)):
    if platform.system() != "Linux" or platform.machine() not in machines:
        die(f"Linux on {' or '.join(machines)} is required")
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

    if memory_limit:
        cgroup = run.Cgroup(256 * 1024 * 1024)
        error = cgroup.error
        cgroup.close()
        if error:
            die(f"cannot limit the memory with a cgroup: {error}; see --skip-memory-limit")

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


def measure(args, build_info):
    print("\n== a short check of the harness", flush=True)
    for script in ("run.py", "recording.py"):
        out = WORK / f"smoke-{script[:-3]}"
        shutil.rmtree(ROOT / out, ignore_errors=True)
        limit = [] if args.skip_memory_limit else ["--memory-limit", "256M"]
        if script == "run.py":
            limit += ([] if args.skip_cold else ["--cold"]) + ["--syscalls"]
        harness(script, "smoke", out, build_info, ["--smoke"] + limit)

    failed = []
    for env_name, script, arguments in measurements():
        arguments = without_skipped(args, arguments)
        if arguments is None:
            continue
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
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    add_skip_arguments(parser)
    args = parser.parse_args()
    user = find_user()
    os.chdir(ROOT)
    user.run(["mkdir", "-p", str(WORK / "tmp"), str(RESULTS)])
    try:
        check_environment(memory_limit=not args.skip_memory_limit)
        measure(args, build(user))
    finally:
        give_back(user)
    print(f"""
Done.  Commit and push the results:

    git switch -c bench/issue-25-results
    git add {RESULTS} ':(exclude)*.log'
    git commit -m "bench: results of the baseline (#25)"
    git push -u origin bench/issue-25-results

env.json contains the CPU, memory, kernel and disks of this machine.""")


if __name__ == "__main__":
    main()
