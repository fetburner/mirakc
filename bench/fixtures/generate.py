#!/usr/bin/env python3
"""Generates reproducible fixtures for the storage evaluation (issue #21).

The same `--seed`, `--base-time`, `--root` and size options always produce the same bytes.
Only the Python standard library is used.  See bench/README.md.
"""

import argparse
import hashlib
import json
import random
import shlex
import shutil
import sys
import time
from datetime import datetime, timedelta, timezone
from pathlib import Path

JST = timezone(timedelta(hours=9))
HOUR_MS = 3_600_000
DAY_MS = 24 * HOUR_MS
SEGMENT_MS = 3 * HOUR_MS

SIZES = {
    # (number of physical channels, services per channel)
    "small": {"GR": (2, 1), "BS": (1, 3), "CS": (1, 4)},
    "full": {"GR": (8, 2), "BS": (6, 3), "CS": (4, 8)},
}

NAME_WORDS = [
    "ニュース", "天気", "ドラマ", "映画", "アニメ", "旅", "料理", "歴史", "科学", "音楽",
    "スポーツ", "中継", "特集", "劇場", "紀行", "探検", "情報", "朝", "夜", "週末",
    "世界", "日本", "街角", "暮らし", "健康", "経済", "討論", "名作", "傑作選", "最前線",
]
SENTENCE_WORDS = [
    "今回は", "話題の", "現地から", "詳しく", "お届けします", "出演者が", "挑戦する",
    "舞台は", "海辺の町", "山あいの村", "都心の", "新しい", "取り組みを", "追いかけた",
    "記録です", "見逃せない", "場面を", "まとめて", "紹介", "していきます",
]

SERVICE_TYPE = 1
VIDEO_TAG = 0
AUDIO_TAG = 16


def dumps(data):
    return json.dumps(data, ensure_ascii=False, separators=(",", ":"))


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def words(rng, pool, low, high):
    return "".join(rng.choice(pool) for _ in range(rng.randint(low, high)))


def service_id(service):
    return service["nid"] * 100_000 + service["sid"]


def program_id(service, eid):
    return service["nid"] * 10_000_000_000 + service["sid"] * 100_000 + eid


def make_channels(size):
    channels = []
    services = []
    for channel_type, (num_channels, per_channel) in SIZES[size].items():
        for n in range(num_channels):
            if channel_type == "GR":
                nid = 32736 + n
                base_sid = 1024 + n * 32
                channel = str(13 + n)
            elif channel_type == "BS":
                nid = 4
                base_sid = 101 + n * 10
                channel = f"BS{n * 2 + 1:02d}_0"
            else:
                nid = 6
                base_sid = 221 + n * 20
                channel = f"CS{n * 2 + 2}"
            config = {"name": f"{channel_type}-{channel}", "type": channel_type, "channel": channel}
            sids = [base_sid + k for k in range(per_channel)]
            channels.append(dict(config, services=sids))
            for k, sid in enumerate(sids):
                services.append(
                    {
                        "nid": nid,
                        "tsid": 30000 + n,
                        "sid": sid,
                        "type": SERVICE_TYPE,
                        "logoId": len(services),
                        "remoteControlKeyId": (n + 1) if channel_type == "GR" else 0,
                        "name": f"{channel_type} テスト放送 {n + 1}-{k + 1}",
                        "channel": config["name"],
                    }
                )
    return channels, services


def epg_channel(channels, name):
    """The `channel` object that mirakc stores in its EPG cache."""
    ch = next(c for c in channels if c["name"] == name)
    return {
        "name": ch["name"],
        "type": ch["type"],
        "channel": ch["channel"],
        "extra_args": "",
        "services": ch["services"],
        "excluded_services": [],
    }


def epg_service(channels, service):
    return {
        "id": service_id(service),
        "type": service["type"],
        "logoId": service["logoId"],
        "remoteControlKeyId": service["remoteControlKeyId"],
        "name": service["name"],
        "channel": epg_channel(channels, service["channel"]),
    }


def make_events(rng, start_ms, end_ms, first_eid):
    """A contiguous timeline, so that some programs cross midnight."""
    events = []
    t = start_ms
    eid = first_eid
    while t < end_ms:
        minutes = rng.choice([5, 15, 30, 30, 30, 55, 60, 60, 90, 120])
        duration = minutes * 60_000
        descriptors = [
            {
                "$type": "ShortEvent",
                "eventName": words(rng, NAME_WORDS, 2, 6),
                "text": words(rng, SENTENCE_WORDS, 8, 24),
            },
            {
                "$type": "Component",
                "streamContent": 1,
                "componentType": 179,
                "componentTag": VIDEO_TAG,
                "languageCode": 6975598,
            },
            {
                "$type": "AudioComponent",
                "streamContent": 2,
                "componentType": 3,
                "componentTag": AUDIO_TAG,
                "simulcastGroupTag": 255,
                "esMultiLingualFlag": False,
                "mainComponentFlag": True,
                "qualityIndicator": 1,
                "samplingRate": 7,
                "languageCode": 6975598,
            },
            {"$type": "Content", "nibbles": [[rng.randrange(12), rng.randrange(8), 15, 15]]},
        ]
        if rng.random() < 0.15:
            descriptors.append(
                {
                    "$type": "Series",
                    "seriesId": rng.randrange(1, 60000),
                    "repeatLabel": 0,
                    "programPattern": 1,
                    "episodeNumber": rng.randrange(1, 24),
                    "lastEpisodeNumber": 24,
                    "seriesName": words(rng, NAME_WORDS, 2, 4),
                }
            )
        events.append(
            {
                "eventId": eid,
                "startTime": t,
                "duration": duration,
                "scrambled": rng.random() < 0.3,
                "descriptors": descriptors,
            }
        )
        t += duration
        eid += 1
    return events


def extended_event(rng, event):
    return {
        "eventId": event["eventId"],
        "startTime": event["startTime"],
        "duration": event["duration"],
        "scrambled": event["scrambled"],
        "descriptors": [
            {
                "$type": "ExtendedEvent",
                "items": [
                    ["番組内容", words(rng, SENTENCE_WORDS, 30, 90)],
                    ["出演者", words(rng, NAME_WORDS, 8, 30)],
                ],
            }
        ],
    }


def segment_events(events, midnight_ms, num_days):
    """Groups events by the 3 hour segment in which they start."""
    segments = [[] for _ in range(num_days * 8)]
    for event in events:
        index = (event["startTime"] - midnight_ms) // SEGMENT_MS
        if 0 <= index < len(segments):
            segments[index].append(event)
    return segments


def split(events, parts):
    """Splits events into at most `parts` non-empty chunks, keeping the order."""
    if not events:
        return []
    size = max(1, -(-len(events) // parts))
    return [events[i : i + size] for i in range(0, len(events), size)]


def eit_sections(service, basic_segments, extended_segments, version):
    """EIT[schedule] sections.  A table holds 4 days (32 segments)."""
    sections = []
    for base_table_id, segments in ((0x50, basic_segments), (0x58, extended_segments)):
        for table in range(2):
            chunked = [split(s, 3) for s in segments[table * 32 : (table + 1) * 32]]
            used = [i for i, chunks in enumerate(chunked) if chunks]
            if not used:
                continue
            last_section_number = used[-1] * 8 + len(chunked[used[-1]]) - 1
            for segment, chunks in enumerate(chunked):
                for i, chunk in enumerate(chunks):
                    sections.append(
                        {
                            "originalNetworkId": service["nid"],
                            "transportStreamId": service["tsid"],
                            "serviceId": service["sid"],
                            "tableId": base_table_id + table,
                            "sectionNumber": segment * 8 + i,
                            "lastSectionNumber": last_section_number,
                            "segmentLastSectionNumber": segment * 8 + len(chunks) - 1,
                            "versionNumber": version,
                            "events": chunk,
                        }
                    )
    return sections


def epg_program(service, event, extended):
    """The `program` object in schedules and records."""
    short = next(d for d in event["descriptors"] if d["$type"] == "ShortEvent")
    video = next(d for d in event["descriptors"] if d["$type"] == "Component")
    audio = next(d for d in event["descriptors"] if d["$type"] == "AudioComponent")
    content = next(d for d in event["descriptors"] if d["$type"] == "Content")
    series = next((d for d in event["descriptors"] if d["$type"] == "Series"), None)
    lv1, lv2, un1, un2 = content["nibbles"][0]
    items = None
    if extended is not None:
        items = dict(extended["descriptors"][0]["items"])
    return {
        "id": program_id(service, event["eventId"]),
        "start_at": event["startTime"],
        "duration": event["duration"],
        "scrambled": event["scrambled"],
        "name": short["eventName"],
        "description": short["text"],
        "extended": items,
        "video": {k: v for k, v in video.items() if k != "$type"},
        "audios": {str(audio["componentTag"]): {k: v for k, v in audio.items() if k != "$type"}},
        "genres": [{"lv1": lv1, "lv2": lv2, "un1": un1, "un2": un2}],
        "series": None if series is None else {k: v for k, v in series.items() if k != "$type"},
        "event_group": None,
    }


def make_epg(rng, root, channels, services, base_ms, args):
    """Writes the input of the fake commands and returns what mirakc is expected to collect."""
    midnight = datetime.fromtimestamp(base_ms / 1000, JST).replace(
        hour=0, minute=0, second=0, microsecond=0
    )
    midnight_ms = int(midnight.timestamp() * 1000)
    num_days = 8  # EIT[schedule] tables 0x50-0x51 and 0x58-0x59

    collected = []  # (service, event, extended event or None)
    cache_units = []
    total = 0
    for service in services:
        sid = service["sid"]
        events = make_events(rng, midnight_ms - DAY_MS, midnight_ms + num_days * DAY_MS, 1)
        yesterday = [e for e in events if e["startTime"] < midnight_ms]
        basic = segment_events(events, midnight_ms, num_days)
        dropped = {i for i in range(len(basic)) if rng.random() < args.missing_rate}
        for i in dropped:
            basic[i] = []
        extended_by_eid = {
            e["eventId"]: extended_event(rng, e)
            for e in events
            if rng.random() < args.extended_rate
        }
        extended = [
            [extended_by_eid[e["eventId"]] for e in seg if e["eventId"] in extended_by_eid]
            for seg in basic
        ]
        sections = eit_sections(service, basic, extended, 1)
        write(root / "eit" / f"{sid}.jsonl", "".join(dumps(s) + "\n" for s in sections))

        updated = []
        for section in sections:
            if rng.random() < args.update_rate:
                section = json.loads(dumps(section))
                section["versionNumber"] += 1
                for event in section["events"]:
                    for descriptor in event["descriptors"]:
                        if descriptor["$type"] == "ShortEvent":
                            descriptor["eventName"] += "（更新）"
            updated.append(section)
        write(root / "eit-updated" / f"{sid}.jsonl", "".join(dumps(s) + "\n" for s in updated))

        for segment in basic:
            total += len(segment)
            for event in segment:
                collected.append((service, event, extended_by_eid.get(event["eventId"])))

        if args.epg_cache:
            # 9 units: yesterday and the 8 days that EIT[schedule] covers.
            days = [segment_events(yesterday, midnight_ms - DAY_MS, 1)]
            days += [basic[d * 8 : (d + 1) * 8] for d in range(num_days)]
            total += sum(len(seg) for seg in days[0])
            units = []
            for day in days:
                segments = []
                for seg in day:
                    basic_sections = [None] * 8
                    extended_sections = [None] * 8
                    for i, chunk in enumerate(split(seg, 3)):
                        basic_sections[i] = {"version": 1, "events": chunk}
                        chunk_extended = [
                            extended_by_eid[e["eventId"]]
                            for e in chunk
                            if e["eventId"] in extended_by_eid
                        ]
                        if chunk_extended:
                            extended_sections[i] = {"version": 1, "events": chunk_extended}
                    segments.append(
                        {
                            "basicSections": basic_sections,
                            "extendedSections": extended_sections,
                        }
                    )
                units.append({"segments": segments})
            sidx = service_id(service)
            cache_units.append([sidx, {"serviceId": sidx, "units": units}])

    if args.epg_cache:
        write(root / "cache" / "schedules.json", dumps(cache_units))
    return collected, total


def make_services_files(root, channels, services, base_ms):
    for service in services:
        ts_service = {k: v for k, v in service.items() if k != "channel"}
        write(root / "services" / f"{service['sid']}.json", dumps(ts_service))
        clock = {
            "nid": service["nid"],
            "tsid": service["tsid"],
            "sid": service["sid"],
            "clock": {"pid": 0x1FF, "pcr": 0, "time": base_ms},
        }
        write(root / "clocks" / f"{service['sid']}.json", dumps(clock))
    write(
        root / "cache" / "services.json",
        dumps([[service_id(s), epg_service(channels, s)] for s in services]),
    )
    write(
        root / "cache" / "clocks.json",
        dumps(
            [
                [service_id(s), {"pid": 0x1FF, "pcr": 0, "time": base_ms}]
                for s in services
            ]
        ),
    )


def options(rng, content_path=None):
    value = {
        "priority": rng.choice([0, 0, 0, 1, 2, 10]),
        "preFilters": [],
        "postFilters": [],
    }
    if content_path is not None:
        value = dict({"contentPath": content_path}, **value)
    return value


def tags(rng):
    return [f"rule-{rng.randrange(10)}"] if rng.random() < 0.3 else []


def make_schedules(rng, root, channels, services, collected, base_ms, count):
    """Schedules of which about 5 % are in the history.

    Active schedules refer to programs in the EIT fixture which start at least 2 hours after the
    base time.  Starting times are shared by several schedules on purpose.
    """
    num_history = min(count // 20, count)
    num_active = count - num_history

    future = [c for c in collected if c[1]["startTime"] >= base_ms + 2 * HOUR_MS]
    if len(future) < num_active:
        sys.exit(f"not enough programs for {num_active} schedules: {len(future)}")
    by_start = {}
    for item in future:
        by_start.setdefault(item[1]["startTime"], []).append(item)
    shared = [items for _, items in sorted(by_start.items()) if len(items) > 1]
    chosen = {}
    # A fifth of the active schedules start at the same time as another one.
    while shared and len(chosen) < num_active // 5:
        items = shared.pop(rng.randrange(len(shared)))
        for item in items[: min(len(items), 4, num_active - len(chosen))]:
            chosen[program_id(item[0], item[1]["eventId"])] = item
    rest = [c for c in future if program_id(c[0], c[1]["eventId"]) not in chosen]
    for item in rng.sample(rest, num_active - len(chosen)):
        chosen[program_id(item[0], item[1]["eventId"])] = item

    states = {"scheduled": 0, "tracking": 0, "waiting": 0, "rescheduling": 0}
    schedules = []
    for pid, (service, event, extended) in sorted(chosen.items()):
        state = rng.choices(list(states), weights=[75, 10, 5, 10])[0]
        states[state] += 1
        schedule = {
            "state": state,
            "program": epg_program(service, event, extended),
            "service": epg_service(channels, service),
            "options": options(rng, f"scheduled/{pid}.m2ts"),
            "tags": tags(rng),
        }
        if state == "rescheduling":
            schedule["failure_reason"] = {"type": "need-rescheduling"}
        schedules.append(schedule)

    # History entries are kept for 72 hours after the program started.
    for n in range(num_history):
        service = rng.choice(services)
        start = base_ms - rng.randrange(1, 48) * HOUR_MS
        event = make_events(rng, start, start + 1, 40000 + n)[0]
        failed = rng.random() < 0.2
        state = "failed" if failed else "finished"
        states[state] = states.get(state, 0) + 1
        pid = program_id(service, event["eventId"])
        schedule = {
            "state": state,
            "program": epg_program(service, event, None),
            "service": epg_service(channels, service),
            "options": options(rng, f"scheduled/{pid}.m2ts"),
            "tags": tags(rng),
        }
        if failed:
            schedule["failure_reason"] = {"type": "schedule-expired"}
        schedules.append(schedule)

    write(root / "recording" / "schedules.v1.json", dumps(schedules))
    return {"active": num_active, "history": num_history, "states": states}


def make_records(rng, root, channels, services, base_ms, count, content_size, unhashed):
    """Record metadata with sparse content files.

    mirakc computes the SHA-256 of the `unhashed` records with a content file at startup.
    """
    broken = max(1, count // 100) if count else 0
    zero_sha256 = hashlib.sha256(bytes(content_size)).hexdigest()
    stats = {"listed": 0, "broken": 0, "without_content": 0, "without_sha256": 0, "statuses": {}}
    broken_indexes = set(rng.sample(range(count), broken))
    content_indexes = [n for n in range(count) if rng.random() < 0.9]
    valid = [n for n in content_indexes if n not in broken_indexes]
    unhashed_indexes = set(rng.sample(valid, min(unhashed, len(valid))))
    content_indexes = set(content_indexes)
    (root / "recording").mkdir(parents=True, exist_ok=True)
    (root / "records").mkdir(parents=True, exist_ok=True)
    for n in range(count):
        service = rng.choice(services)
        # Spread over the last 90 days.  `n` keeps the start times, and so the IDs, unique.
        start = base_ms - 90 * DAY_MS + n * (89 * DAY_MS // max(count, 1))
        event = make_events(rng, start, start + 1, 1 + n % 60000)[0]
        pid = program_id(service, event["eventId"])
        record_id = f"{start:016X}{pid:016X}"
        content_path = f"records-content/{record_id}.m2ts"
        status = rng.choices(["Finished", "Failed", "Canceled"], weights=[88, 10, 2])[0]
        stats["statuses"][status] = stats["statuses"].get(status, 0) + 1
        recording_status = status
        if status == "Failed":
            recording_status = {"Failed": {"reason": {"type": "pipeline-error", "exitCode": 1}}}
        record = {
            "id": record_id,
            "program": epg_program(service, event, None),
            "service": epg_service(channels, service),
            "options": options(rng),
            "tags": tags(rng),
            "recording_status": recording_status,
            "recording_start_time": start,
            "recording_end_time": start + event["duration"],
            "recording_duration": event["duration"],
            "content_path": content_path,
            "content_type": "video/MP2T",
        }
        has_content = n in content_indexes
        has_sha256 = has_content and n not in unhashed_indexes
        if has_sha256:
            record["content_sha256"] = zero_sha256
        text = dumps(record)
        if n in broken_indexes:
            text = text[: len(text) // 2]
            stats["broken"] += 1
        else:
            stats["listed"] += 1
            stats["without_content"] += 0 if has_content else 1
            stats["without_sha256"] += 1 if has_content and not has_sha256 else 0
        write(root / "records" / f"{record_id}.record.json", text)
        if has_content:
            path = root / "recording" / content_path
            path.parent.mkdir(parents=True, exist_ok=True)
            with open(path, "wb") as f:
                f.truncate(content_size)
    return stats


def make_config(root, channels, port, strings_yaml):
    bin_dir = root / "bin"
    fake_arib = f"sh {shlex.quote(str(bin_dir / 'fake-arib.sh'))} {shlex.quote(str(root))}"
    sids = "{{#sids}} --sids={{{.}}}{{/sids}}"
    config = {
        "epg": {"cache-dir": str(root / "cache")},
        "resource": {"strings-yaml": str(strings_yaml)},
        "server": {"addrs": [{"http": f"127.0.0.1:{port}"}]},
        "recording": {
            "basedir": str(root / "recording"),
            "records-dir": str(root / "records"),
        },
        "channels": channels,
        # The defaults run `mirakc-arib`, and mirakc doesn't start if it's not installed.
        "filters": {
            "service-filter": {"command": "cat"},
            "program-filter": {"command": "cat"},
        },
        "timeshift": {"command": "cat"},
        "tuners": [
            {
                "name": f"fake-{n}",
                "types": ["GR", "BS", "CS"],
                "command": f"sh {shlex.quote(str(bin_dir / 'fake-tuner.sh'))}",
                "decoded": True,
            }
            for n in range(4)
        ],
        "jobs": {
            "scan-services": {"command": f"{fake_arib} scan-services{sids}"},
            "sync-clocks": {"command": f"{fake_arib} sync-clocks{sids}"},
            "update-schedules": {"command": f"{fake_arib} collect-eits{sids}"},
        },
    }
    # JSON is a subset of YAML.
    write(root / "config.yml", json.dumps(config, indent=2) + "\n")


def generate(args):
    root = Path(args.out).resolve()
    if root.exists() and any(root.iterdir()):
        sys.exit(f"{root} is not empty")
    root.mkdir(parents=True, exist_ok=True)

    here = Path(__file__).resolve().parent
    (root / "bin").mkdir()
    for name in ("fake-arib.sh", "fake-tuner.sh"):
        shutil.copyfile(here / name, root / "bin" / name)

    base_ms = args.base_time
    strings_yaml = Path(args.strings_yaml).resolve()

    def rng(part):
        # Each part has its own stream, so that e.g. `--records` does not change the EPG.
        return random.Random(f"{args.seed}:{part}")

    channels, services = make_channels(args.size)
    make_services_files(root, channels, services, base_ms)
    collected, programs = make_epg(rng("epg"), root, channels, services, base_ms, args)
    make_config(root, channels, args.port, strings_yaml)
    schedules = make_schedules(
        rng("schedules"), root, channels, services, collected, base_ms, args.schedules
    )
    unhashed = args.unhashed
    if unhashed is None:
        unhashed = min(args.records // 20, 100)
    records = make_records(
        rng("records"),
        root,
        channels,
        services,
        base_ms,
        args.records,
        args.content_size,
        unhashed,
    )

    manifest = {
        "seed": args.seed,
        "base_time": base_ms,
        "size": args.size,
        "epg_cache": args.epg_cache,
        "missing_rate": args.missing_rate,
        "extended_rate": args.extended_rate,
        "update_rate": args.update_rate,
        "content_size": args.content_size,
        "expected": {
            "services": len(services),
            "programs": programs,
            "schedules": schedules,
            "records": records,
        },
    }
    write(root / "manifest.json", json.dumps(manifest, indent=2) + "\n")
    return manifest


def parse_args(argv=None):
    repo = Path(__file__).resolve().parents[2]
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", required=True, help="an empty or new directory")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument(
        "--base-time",
        type=int,
        default=None,
        help="UNIX time in milliseconds regarded as now (default: the current minute)",
    )
    parser.add_argument("--size", choices=sorted(SIZES), default="full", help="services")
    parser.add_argument("--schedules", type=int, default=100)
    parser.add_argument("--records", type=int, default=1000)
    parser.add_argument("--content-size", type=int, default=188 * 1000)
    parser.add_argument(
        "--unhashed",
        type=int,
        default=None,
        help="records whose SHA-256 is not yet computed (default: 5 %%, at most 100)",
    )
    parser.add_argument("--missing-rate", type=float, default=0.02, help="of EIT segments")
    parser.add_argument("--extended-rate", type=float, default=0.6, help="of programs")
    parser.add_argument("--update-rate", type=float, default=0.05, help="of EIT sections")
    parser.add_argument(
        "--epg-cache",
        action="store_true",
        help="also write cache/schedules.json with 9 days, including yesterday",
    )
    parser.add_argument("--port", type=int, default=40772)
    parser.add_argument("--strings-yaml", default=str(repo / "resources" / "strings.yml"))
    args = parser.parse_args(argv)
    if args.base_time is None:
        args.base_time = int(time.time() // 60 * 60 * 1000)
    return args


def main():
    manifest = generate(parse_args())
    print(json.dumps(manifest["expected"], indent=2))


if __name__ == "__main__":
    main()
