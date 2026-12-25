#!/usr/bin/env python3
"""Compares A, A' and B on an x86_64 or aarch64 machine (issues #31 and #33).

    sudo python3 bench/compare.py

First the settings of SQLite are measured with B alone, and then A, A' and B are measured in turn,
round by round.  B is measured with both journal modes, so that the setting can be chosen from the
first results without measuring the comparison again.

Root is needed to drop the page cache and to limit the memory with a cgroup.  mirakc is built as
the user who ran sudo.  Measurements which have a result are skipped, so the script can be
interrupted and run again.  In a container, run it as root without sudo, and skip what the
container cannot do with `--skip-cold` and `--skip-memory-limit`.  See bench/README.md.
"""

import argparse
import os
import platform
import shutil
import subprocess
import sys
from datetime import datetime, timezone

import baseline
from baseline import PORT, ROOT, TOOLCHAIN, WORK

RESULTS = baseline.Path("bench/results/31")
# Begins the names of the environments, so that the results of the machines are not mixed.
ARCH = platform.machine()
# What is measured.  The same commits are used even if the measurements are resumed later.
COMMITS = {
    "A": baseline.A_COMMIT,
    # main with the countermeasures of #13, #14, #15 and #17
    "A-prime": "927c299243cb2f53c68c4d4fd73202b29775b42a",
    "B": "9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63",
}


def sqlite(journal_mode, synchronous, cache_mib):
    return [
        "--storage", "sqlite", "--sqlite", f"journal-mode={journal_mode}",
        "--sqlite", f"synchronous={synchronous}", "--sqlite", f"cache-size={cache_mib << 20}",
    ]


# The settings which satisfy the contract.  In the WAL mode, `extra` is the same as `full`.
SETTINGS = {
    f"B-{name}-{cache}m": sqlite(name, synchronous, cache)
    for name, synchronous in (("wal", "full"), ("delete", "extra"))
    for cache in (4, 1, 16)
}
# (name, binary, arguments)
CONFIGURATIONS = [
    ("A", "A", []),
    ("A-prime", "A-prime", []),
    ("B-wal", "B", sqlite("wal", "full", 4)),
    ("B-delete", "B", sqlite("delete", "extra", 4)),
]

LARGE = ["--schedules", "1000", "--records", "10000"]
SMALL = ["--schedules", "10", "--records", "100"]
MEMORY_LIMIT = ["--memory-limit", "256M"]
# Schedules are added and removed during the recordings, so that checkpoints overlap with them.
WRITES = ["--write-interval", "0.2"]
ONE_RUN = ["--runs", "1"]
SYSCALLS = [
    "--syscalls", "--runs", "1", "--startup-trials", "1", "--requests", "20", "--warmup", "0",
]


def selections():
    """(name of the environment, script, configuration, arguments)"""
    for name, settings in SETTINGS.items():
        configuration = (name, "B", settings)
        yield (f"{ARCH}-select", "run.py", configuration, LARGE + ONE_RUN + [
            "--startup-trials", "3", "--requests", "200", "--cold", "--syscalls",
        ])
        yield (f"{ARCH}-select-rec", "recording.py", configuration, LARGE + ONE_RUN + WRITES)


def comparisons(numbers):
    """In turn, so that the configurations which are compared are measured close in time."""
    per_round = []
    for suffix, limit in (("", []), ("-mem256m", MEMORY_LIMIT)):
        per_round.append((f"{ARCH}-large{suffix}", "run.py", LARGE + limit + ONE_RUN + ["--cold"]))
        per_round.append((f"{ARCH}-large-rec{suffix}", "recording.py", LARGE + limit + ONE_RUN))
        per_round.append((f"{ARCH}-small{suffix}", "run.py", SMALL + limit + ONE_RUN + ["--cold"]))
    per_round.append((f"{ARCH}-large-rec-writes", "recording.py", LARGE + ONE_RUN + WRITES))
    for number in numbers:
        for env_name, script, arguments in per_round:
            for configuration in CONFIGURATIONS:
                yield f"{env_name}-r{number}", script, configuration, arguments
        if number == 1:
            for configuration in CONFIGURATIONS:
                yield f"{ARCH}-syscalls", "run.py", configuration, LARGE + SYSCALLS


def measurements(rounds, part=None):
    """All the measurements, or those of a part: `select` or `round-<N>`."""
    if part in (None, "select"):
        yield from selections()
    if part is None:
        yield from comparisons(range(1, rounds + 1))
    elif part != "select":
        yield from comparisons([int(part.removeprefix("round-"))])


def is_done(label, env_name):
    suffix = f"{label}-{env_name}"
    for out in (ROOT / RESULTS).glob(f"*-{suffix}"):
        # After the time, such as `20270101T000000Z-`.
        if out.name[17:] != suffix or not (out / "summary.md").exists():
            continue
        # recording.py appends the verdict after the figures.
        if "-rec" not in env_name or "## Recording integrity" in (out / "summary.md").read_text():
            return True
    return False


def build(user, name):
    """Builds `COMMITS[name]` in a worktree and returns the path of a copy of the binary."""
    commit = COMMITS[name]
    worktree = WORK / name
    binary = WORK / f"mirakc-{name}"
    if not (ROOT / worktree).exists():
        have = user.run(["git", "cat-file", "-e", f"{commit}^{{commit}}"], check=False)
        if have.returncode:
            user.run(["git", "fetch", "origin", commit])
        user.run(["git", "worktree", "add", "--detach", str(worktree), commit])
    else:
        user.run(["git", "checkout", "--detach", commit], cwd=ROOT / worktree)
    user.run(["cargo", f"+{TOOLCHAIN}", "build", "--locked", "--release"], cwd=ROOT / worktree)
    user.run(["cp", str(worktree / "target/release/mirakc"), str(binary)])
    return binary


def harness(script, label, env_name, binary, out, build_info, arguments):
    """Returns False if the measurement failed."""
    argv = [
        sys.executable, f"bench/harness/{script}", "--binary", str(binary), "--label", label,
        "--env-name", env_name, "--out", str(out), "--port", str(PORT),
        "--workdir", str(WORK / "tmp"), "--build-info", build_info,
    ] + arguments
    print(f"\n== {label} {env_name}: {datetime.now():%m-%d %H:%M:%S}", flush=True)
    # For the compile options of SQLite.
    env = dict(os.environ, RUST_LOG="info,mirakc_core::sqlite=debug")
    code = subprocess.run(argv, cwd=ROOT, env=env).returncode
    # recording.py exits with 1 if a recording is broken, which is a result too.
    return code in (0, 1) and (ROOT / out / "summary.md").exists()


def check_harness(args, binaries, build_info):
    print("\n== a short check of the harness", flush=True)
    for label, name, settings in (CONFIGURATIONS[1], CONFIGURATIONS[2]):
        for script in ("run.py", "recording.py"):
            out = WORK / f"smoke-{label}-{script[:-3]}"
            shutil.rmtree(ROOT / out, ignore_errors=True)
            arguments = settings + ["--smoke"]
            if not args.skip_memory_limit:
                arguments += MEMORY_LIMIT
            if script == "run.py":
                arguments += ([] if args.skip_cold else ["--cold"]) + ["--syscalls"]
            else:
                arguments += WRITES
            if not harness(script, label, "smoke", binaries[name], out, build_info, arguments):
                baseline.die(f"{script} does not work with {label}, see {out}")


def measure(args, binaries, build_info):
    check_harness(args, binaries, build_info)
    failed = []
    broken = []
    base_times = {}
    for env_name, script, (label, name, settings), arguments in measurements(args.rounds, args.part):
        arguments = baseline.without_skipped(args, arguments)
        if arguments is None:
            continue
        if is_done(label, env_name):
            print(f"\n== {label} {env_name}: skipped, there is a result")
            continue
        # The same fixture for the configurations which are compared.
        base_time = base_times.setdefault(
            (env_name, script), int(datetime.now().timestamp() // 60 * 60 * 1000)
        )
        stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        out = RESULTS / f"{stamp}-{label}-{env_name}"
        arguments = arguments + settings + ["--base-time", str(base_time)]
        if not harness(script, label, env_name, binaries[name], out, build_info, arguments):
            failed.append(str(out))
        elif "\nFAIL (" in (ROOT / out / "summary.md").read_text():
            broken.append(str(out))
    if broken:
        print("\nwarning: recordings were broken, see summary.md in:", *broken, sep="\n  ")
    if failed:
        print("\nwarning: these measurements failed; run again to retry them:", *failed, sep="\n  ")


def part_name(text):
    if text == "select" or (text.startswith("round-") and text[6:].isdigit()):
        return text
    raise argparse.ArgumentTypeError("`select` or `round-<N>`")


def parse_args(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--rounds", type=int, default=5,
        help="of the comparison; the plan needs 5, and a result of fewer rounds can be extended",
    )
    parser.add_argument(
        "--part", type=part_name,
        help="`select` or `round-<N>`, in order to divide the measurements among jobs",
    )
    parser.add_argument("--list", action="store_true", help="list the measurements and exit")
    baseline.add_skip_arguments(parser)
    return parser.parse_args(argv)


def main():
    args = parse_args()
    if args.list:
        for env_name, script, (label, _, _), arguments in measurements(args.rounds, args.part):
            arguments = baseline.without_skipped(args, arguments)
            if arguments is None:
                continue
            state = "done" if is_done(label, env_name) else "todo"
            print(state, script, label, env_name, *arguments)
        return
    user = baseline.find_user()
    os.chdir(ROOT)
    user.run(["mkdir", "-p", str(WORK / "tmp"), str(RESULTS)])
    try:
        baseline.check_environment(
            memory_limit=not args.skip_memory_limit, machines=("x86_64", "aarch64")
        )
        if not shutil.which("rustup", path=f"{user.home}/.cargo/bin:{os.environ.get('PATH')}"):
            baseline.die("rustup is required to build mirakc")
        user.run(["rustup", "toolchain", "install", TOOLCHAIN, "--profile", "minimal"])
        binaries = {name: build(user, name) for name in COMMITS}
        rustc = user.run(["rustc", f"+{TOOLCHAIN}", "--version"], capture_output=True, text=True)
        build_info = f"{rustc.stdout.strip()}, cargo build --locked --release"
        measure(args, binaries, build_info)
    finally:
        baseline.give_back(user)
    print(f"""
Done.  Commit and push the results:

    git switch -c bench/issue-31-results
    git add {RESULTS} ':(exclude)*.log'
    git commit -m "bench: results of the comparison (#31)"
    git push -u origin bench/issue-31-results""")


if __name__ == "__main__":
    main()
