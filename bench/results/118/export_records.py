#!/usr/bin/env python3
"""Writes the records in the database of mirakc to `<id>.record.json` files (#118).

    export_records.py <recording.basedir>/mirakc.sqlite3 <new directory>

The directory must not exist.  The files are written into a new `<directory>.tmp-*`, which is
renamed at the end, so the directory is either complete or absent.  Nothing is removed: an export
which is interrupted leaves the temporary directory.  The database is only read.
"""

import argparse
import os
import sqlite3
import sys
import tempfile
from pathlib import Path


def export(database, directory):
    if directory.exists():
        raise SystemExit(f"{directory} already exists")
    conn = sqlite3.connect(f"file:{database}?mode=ro", uri=True, isolation_level=None)
    try:
        # One read transaction, so the files are of one moment.
        conn.execute("BEGIN")
        partial = Path(tempfile.mkdtemp(prefix=f"{directory.name}.tmp-", dir=directory.parent))
        partial.chmod(0o755)
        count = 0
        for record_id, data in conn.execute("SELECT id, data FROM records ORDER BY id"):
            if "/" in record_id or record_id.startswith("."):
                raise SystemExit(f"unexpected record id: {record_id!r}")
            with open(partial / f"{record_id}.record.json", "x", encoding="utf-8") as f:
                f.write(data)
                f.flush()
                os.fsync(f.fileno())
            count += 1
    finally:
        conn.close()
    sync_directory(partial)
    partial.rename(directory)
    sync_directory(directory.parent)
    return count


def sync_directory(path):
    fd = os.open(path, os.O_RDONLY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("database", type=Path)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    print(export(args.database, args.directory.resolve()), file=sys.stderr)


if __name__ == "__main__":
    main()
