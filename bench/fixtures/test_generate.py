import filecmp
import json
import shutil
import tempfile
import unittest
from pathlib import Path

import generate


def files(root):
    return sorted(p.relative_to(root) for p in Path(root).rglob("*") if p.is_file())


class GenerateTest(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)

    def generate(self, *extra):
        out = self.tmp / "fixture"
        if out.exists():
            shutil.rmtree(out)
        argv = ["--out", str(out), "--size", "small", "--base-time", "1800000000000"]
        argv += ["--schedules", "40", "--records", "200", "--epg-cache", *extra]
        return generate.generate(generate.parse_args(argv)), out

    def test_same_seed_gives_same_bytes(self):
        _, out = self.generate()
        first = self.tmp / "first"
        out.rename(first)
        _, out = self.generate()
        self.assertEqual(files(first), files(out))
        for path in files(first):
            self.assertTrue(filecmp.cmp(first / path, out / path, shallow=False), path)

    def test_another_seed_gives_other_bytes(self):
        _, out = self.generate()
        before = (out / "recording" / "schedules.v1.json").read_bytes()
        _, out = self.generate("--seed", "2")
        self.assertNotEqual(before, (out / "recording" / "schedules.v1.json").read_bytes())

    def test_manifest_matches_files(self):
        manifest, out = self.generate()
        expected = manifest["expected"]

        schedules = json.loads((out / "recording" / "schedules.v1.json").read_text())
        history = [s for s in schedules if s["state"] in ("finished", "failed")]
        self.assertEqual(len(history), expected["schedules"]["history"])
        self.assertEqual(len(schedules) - len(history), expected["schedules"]["active"])
        ids = [s["program"]["id"] for s in schedules]
        self.assertEqual(len(ids), len(set(ids)))

        listed, broken, unhashed = 0, 0, 0
        for path in (out / "records").glob("*.record.json"):
            try:
                record = json.loads(path.read_text())
            except json.JSONDecodeError:
                broken += 1
                continue
            listed += 1
            has_content = (out / "recording" / record["content_path"]).is_file()
            unhashed += has_content and "content_sha256" not in record
        self.assertEqual(listed, expected["records"]["listed"])
        self.assertEqual(broken, expected["records"]["broken"])
        self.assertEqual(unhashed, expected["records"]["without_sha256"])


if __name__ == "__main__":
    unittest.main()
