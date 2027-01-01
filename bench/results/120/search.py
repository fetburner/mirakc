#!/usr/bin/env python3
"""Times external searches of programs, with and without the generated columns (#120).

    search.py <d3> <generated>
"""
import argparse
import json
import sqlite3
import statistics
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import measure  # noqa: E402

PLAIN_START = "json_extract(data, '$.start_at')"
PLAIN_END = "(json_extract(data, '$.start_at') + json_extract(data, '$.duration'))"
PLAIN_NAME = "json_extract(data, '$.name')"
HOUR = 3600 * 1000


def queries(start, end, name, at):
    return {
        "range_6h": (f"SELECT program_id, data FROM programs WHERE {start} >= ? AND {start} < ?",
                     (at, at + 6 * HOUR)),
        "on_air": (f"SELECT program_id, data FROM programs "
                   f"WHERE {start} > ? AND {start} <= ? AND {end} > ?",
                   (at - 24 * HOUR, at, at)),
        "title_data": (f"SELECT program_id, data FROM programs WHERE {name} LIKE ?", ("%討論%",)),
        "title_ids": (f"SELECT program_id FROM programs WHERE {name} LIKE ?", ("%討論%",)),
    }


def stored_copy(source, path):
    """The same table with STORED generated columns.  It's a variant only of the database."""
    source.execute("VACUUM INTO ?", (str(path),))
    conn = sqlite3.connect(path)
    conn.executescript(f"""
        ALTER TABLE programs RENAME TO old;
        CREATE TABLE programs (
            program_id INTEGER PRIMARY KEY, service_id INTEGER NOT NULL, seq INTEGER NOT NULL,
            data TEXT NOT NULL, api TEXT NOT NULL,
            start_at INTEGER GENERATED ALWAYS AS ({PLAIN_START}) STORED,
            end_at INTEGER GENERATED ALWAYS AS ({PLAIN_END}) STORED,
            name TEXT GENERATED ALWAYS AS ({PLAIN_NAME}) STORED) STRICT;
        INSERT INTO programs (program_id, service_id, seq, data, api)
            SELECT program_id, service_id, seq, data, api FROM old;
        DROP TABLE old;
        CREATE INDEX programs_service_id ON programs (service_id, seq);
        CREATE INDEX programs_start_at ON programs (start_at);
        VACUUM;
    """)
    return conn


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("d3", type=Path)
    parser.add_argument("generated", type=Path)
    parser.add_argument("--rounds", type=int, default=30)
    args = parser.parse_args()
    base_time = measure.run.current_minute()
    with tempfile.TemporaryDirectory(prefix="mirakc-120-") as work:
        dbs = {}
        for index, (name, binary) in enumerate((("d3", args.d3), ("generated", args.generated))):
            root = measure.prepare(
                Path(work), str(binary.resolve()), base_time, 41100 + index, True)
            dbs[name] = sqlite3.connect(root / "cache" / "epg.sqlite3")
        at = dbs["d3"].execute(
            f"SELECT {PLAIN_START} FROM programs ORDER BY 1 LIMIT 1 OFFSET "
            "(SELECT COUNT(*) / 2 FROM programs)").fetchone()[0]
        dbs["stored"] = stored_copy(dbs["d3"], Path(work) / "stored.sqlite3")
        variants = {
            "d3": queries(PLAIN_START, PLAIN_END, PLAIN_NAME, at),
            "generated": queries("start_at", "end_at", "name", at),
            "stored": queries("start_at", "end_at", "name", at),
        }
        for name, conn in dbs.items():
            pages, size = (conn.execute(f"PRAGMA {p}").fetchone()[0]
                           for p in ("page_count", "page_size"))
            free = conn.execute("PRAGMA freelist_count").fetchone()[0]
            print(json.dumps({"config": name, "bytes": (pages - free) * size}))
        for query in variants["d3"]:
            results = {}
            for name, conn in dbs.items():
                sql, params = variants[name][query]
                plan = [row[3] for row in conn.execute("EXPLAIN QUERY PLAN " + sql, params)]
                times = []
                for _ in range(args.rounds):
                    started = time.perf_counter()
                    rows = conn.execute(sql, params).fetchall()
                    times.append((time.perf_counter() - started) * 1000)
                results[name] = sorted(rows)
                print(json.dumps({"query": query, "config": name, "rows": len(rows),
                                  "median_ms": round(statistics.median(times), 3),
                                  "plan": plan}, ensure_ascii=False))
            assert results["d3"] == results["generated"] == results["stored"], query
        print(json.dumps({"sqlite": sqlite3.sqlite_version}))


if __name__ == "__main__":
    main()
