#!/usr/bin/env python3
"""Changes the EIT of one reserved program, and sees whether its schedule is removed (#142).

    faults.py <d3> <name>=<mirakc>...

<d3> imports the fixture.  One JSON object for each binary and scenario is written to the
standard output.  Linux only.
"""

import argparse
import json
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[0] / "117"))

import faults as base  # noqa: E402


class Eit:
    """The sections of the collector of the fixture."""

    def __init__(self, root):
        self.files = {path: [json.loads(line) for line in path.read_text().splitlines()]
                      for path in sorted((root / "eit").glob("*.jsonl"))}

    def pad(self):
        """Adds the empty sections which the fixture omits: a segment without events is sent as
        a section without events (ETSI TS 101 211, 4.1.4.2.1)."""
        for path, sections in self.files.items():
            tables = {}
            for s in sections:
                if s["tableId"] in (0x50, 0x51):
                    key = (s["originalNetworkId"], s["serviceId"], s["tableId"])
                    tables.setdefault(key, []).append(s)
            for table in tables.values():
                used = {segment_of(s) for s in table}
                for segment in range(table[0]["lastSectionNumber"] // 8):
                    if segment not in used:
                        sections.append(dict(table[0], sectionNumber=segment * 8,
                                             segmentLastSectionNumber=segment * 8, events=[]))
        return self

    def save(self):
        for path, sections in self.files.items():
            path.write_text("".join(json.dumps(s) + "\n" for s in sections))

    def find(self, program):
        """The file and the sections of EIT[schedule] which have the program."""
        for path, sections in self.files.items():
            found = [s for s in sections
                     if s["serviceId"] == program["serviceId"]
                     and s["originalNetworkId"] == program["networkId"]
                     and any(e["eventId"] == program["eventId"] for e in s["events"])]
            if found:
                return path, found
        raise LookupError(program["eventId"])


def segment_of(section):
    return section["sectionNumber"] // 8


def siblings(sections, section):
    """The sections of the segment of `section`, including it."""
    return [s for s in sections
            if (s["serviceId"], s["originalNetworkId"], s["tableId"], segment_of(s))
            == (section["serviceId"], section["originalNetworkId"], section["tableId"],
                segment_of(section))]


def take(eit, program):
    """Removes the events of the program and returns the one of EIT[schedule basic].  The version
    of every sub-table which had it is updated."""
    path, found = eit.find(program)
    taken = None
    for section in found:
        for event in list(section["events"]):
            if event["eventId"] == program["eventId"]:
                section["events"].remove(event)
                if section["tableId"] in (0x50, 0x51):
                    taken = event
    tables = {section["tableId"] for section in found}
    version = (found[0]["versionNumber"] + 1) % 32
    for section in eit.files[path]:
        if section["serviceId"] == program["serviceId"] and section["tableId"] in tables \
                and section["originalNetworkId"] == program["networkId"]:
            section["versionNumber"] = version
    return taken


def choose(fixture):
    """A reserved program which starts later than 6 hours from now, in a segment of EIT[schedule
    basic] which has two sections or more."""
    eit = Eit(fixture.root)
    now = time.time() * 1000
    for schedule in fixture.get("/api/recording/schedules"):
        program = schedule["program"]
        if not now + 6 * 3600e3 < program["startAt"] < now + 48 * 3600e3:
            continue
        path, found = eit.find(program)
        basic = [s for s in found if s["tableId"] == 0x50]
        if basic and len(siblings(eit.files[path], basic[0])) >= 2:
            return eit, path, program, basic[0]
    raise LookupError("no program")


def apply(f, step, eit, program, label="collected"):
    eit.save()
    f.wait_collections()
    step(label, program)


def removed(f, step):
    """The program is cancelled.  Every section is received."""
    eit, path, program, _ = choose(f)
    take(eit, program)
    apply(f, step, eit, program)


def move(eit, path, program, section, target):
    event = take(eit, program)
    event["startTime"] += (segment_of(target) - segment_of(section)) * 3 * 3600 * 1000
    target["events"].append(event)


def later_section(eit, path, section):
    """A section of the segment two segments after that of `section`."""
    return next(s for s in eit.files[path]
                if (s["serviceId"], s["originalNetworkId"], s["tableId"], segment_of(s))
                == (section["serviceId"], section["originalNetworkId"], section["tableId"],
                    segment_of(section) + 2))


def moved(f, step):
    """The program moves to a later segment.  Every section is received."""
    eit, path, program, section = choose(f)
    move(eit, path, program, section, later_section(eit, path, section))
    apply(f, step, eit, program)


def move_unobserved(f):
    eit, path, program, section = choose(f)
    target = later_section(eit, path, section)
    move(eit, path, program, section, target)
    eit.files[path].remove(target)
    return eit, path, program, target


def moved_unobserved(f, step):
    """The program moves to a later segment, whose section is not received until later."""
    eit, path, program, target = move_unobserved(f)
    apply(f, step, eit, program)
    eit.files[path].append(target)
    apply(f, step, eit, program, "recovered")


def mixed_versions(f, step):
    """The program moves to another section of the segment, which is not received, so that the
    segment has sections of two versions."""
    eit, path, program, section = choose(f)
    sections = siblings(eit.files[path], section)
    target = next(s for s in sections if s is not section)
    take(eit, program)
    eit.files[path].remove(target)
    apply(f, step, eit, program)


def restart_unobserved(f, step):
    """As `moved_unobserved`, and the server restarts while the section is not received."""
    eit, path, program, target = move_unobserved(f)
    apply(f, step, eit, program)
    f.stop()
    f.start()
    step("restarted", program)
    f.wait_collections()
    step("collected_again", program)
    eit.files[path].append(target)
    apply(f, step, eit, program, "recovered")


def restart_removed(f, step):
    """The program is cancelled while the server is stopped."""
    eit, path, program, _ = choose(f)
    f.stop()
    take(eit, program)
    eit.save()
    f.start()
    step("restarted", program)
    f.wait_collections()
    step("collected", program)


SCENARIOS = [removed, moved, moved_unobserved, mixed_versions, restart_unobserved,
             restart_removed]


def reserved(fixture, program):
    """How many hours later the reserved program starts now.  None if it is not reserved."""
    for schedule in fixture.get("/api/recording/schedules"):
        if schedule["program"]["id"] == program["id"]:
            return (schedule["program"]["startAt"] - program["startAt"]) / 3600e3


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("d3", type=Path)
    parser.add_argument("binaries", nargs="+", metavar="name=mirakc")
    args = parser.parse_args()
    importer = str(args.d3.resolve())
    for scenario in SCENARIOS:
        for item in args.binaries:
            name, binary = item.split("=", 1)
            with tempfile.TemporaryDirectory(prefix="mirakc-142-") as work:
                fixture = base.Fixture(work, str(Path(binary).resolve()), importer)

                def step(label, program=None):
                    result = {"scenario": scenario.__name__, "config": name, "step": label,
                              **fixture.observe()}
                    if program:
                        result["moved_hours"] = reserved(fixture, program)
                    print(json.dumps(result), flush=True)

                Eit(fixture.root).pad().save()
                fixture.start()
                try:
                    # Two collections, so that every section has been observed once.
                    fixture.wait_collections(2)
                    step("before")
                    scenario(fixture, step)
                finally:
                    if fixture.server:
                        fixture.stop()


if __name__ == "__main__":
    main()
