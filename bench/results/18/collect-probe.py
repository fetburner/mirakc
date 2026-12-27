"""usage: collect-probe.py <mirakc built with collect-probe.patch> <bench dir>"""
import json, os, re, shutil, sys, tempfile, time
from pathlib import Path
sys.path.insert(0, str(Path(sys.argv[2]).resolve() / "harness"))
import run
os.environ["RUST_LOG"] = "info"
binary = sys.argv[1]
workdir = Path(tempfile.mkdtemp())
args = run.parse_args(["--binary", binary, "--label", "m", "--out", str(workdir / "out"), "--schedules", "10",
                       "--records", "100", "--port", "40996", "--base-time", str(int(time.time() // 60) * 60000)])
root = workdir / "root"
expected = run.prepare(args, root)
config = json.loads((root / "config.yml").read_text())
config["jobs"]["update-schedules"]["schedule"] = "*/20 * * * * * *"
(root / "config.yml").write_text(json.dumps(config, indent=2) + "\n")
server = run.Server(args, root, args.port)
ansi = re.compile(r"\x1b\[[0-9;]*m")
lines = lambda: [ansi.sub("", l) for l in server.log_path.read_text(errors="replace").splitlines()]
def saved(n):
    server.wait_until(lambda: sum("mirakc_core::epg" in l and "Saved schedules" in l for l in lines()) >= n, 200)
    time.sleep(1)
try:
    run.wait_ready(server, expected, 60)
    saved(2)
    flag = root / "use-updated-eit"
    for n in range(6):
        start = len(lines())
        cpu = run.process_stats(server.pid)["cpu_ms"]
        if n % 2: flag.unlink() if flag.exists() else flag.touch()
        saved(3 + n)
        new = lines()[start:]
        def total(key, tag):
            return sum(int(m.group(1)) for l in new if tag in l and (m := re.search(key + r"=(\d+)", l))) / 1000
        print(f"{'changed' if n % 2 else 'unchanged'}: cpu {run.process_stats(server.pid)['cpu_ms'] - cpu:.0f} ms, "
              f"load {total('load_us', 'PROBE load'):.0f} ms (decode {total('decode_us', 'PROBE load'):.0f} ms, "
              f"{total('bytes', 'PROBE load') / 1000:.1f} MB), collect {total('collect_us', 'PROBE collect'):.0f} ms, "
              f"loads {sum('PROBE load' in l for l in new)}")
finally:
    server.stop()
shutil.rmtree(workdir, ignore_errors=True)
