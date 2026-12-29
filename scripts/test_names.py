"""Tests of scripts/names.py, run by scripts/check.sh."""

import unittest

import names

ROADMAP = "## 0.1 Tool (done)\n## 0.2 Loop (this version)\n## 0.3 Meaning\n"
MOVED = "## 0.1 Tool (done)\n## 0.2 Loop (done)\n## 0.3 Meaning (this version)\n"
SKIPPED = "## 0.1 Tool (done)\n## 0.2 Loop\n## 0.3 Meaning (this version)\n"


def log(new, old):
    return f"# Changelog\n\n## {new} - 2026-01-02\ntext\n\n## {old} - 2026-01-01\ntext\n"


class Names(unittest.TestCase):
    def test_versions(self):
        for new, old, roadmap, good in [
            ("0.2.3", "0.2.2", ROADMAP, True),
            ("0.2.10", "0.2.9", ROADMAP, True),
            ("0.3.0", "0.2.9", MOVED, True),
            ("0.3.0", "0.2.2", ROADMAP, False),  # a new command is not a new step
            ("0.3.0", "0.2.2", SKIPPED, False),  # the gate before it is still open
            ("0.2.4", "0.2.2", ROADMAP, False),
            ("0.2.2", "0.2.2", ROADMAP, False),
            ("0.3.1", "0.2.2", MOVED, False),
            ("1.0.0", "0.2.2", ROADMAP, False),
        ]:
            with self.subTest(new=new, old=old):
                self.assertEqual(not names.versions(log(new, old), roadmap), good)

    def test_one_entry_is_not_silently_right(self):
        self.assertTrue(names.versions("## 0.2.3 - 2026-01-01\n", ROADMAP))

    def test_commits(self):
        good = ["fix: show paths", "feat!: drop a field", "build(deps): bump the actions group", "chore: release 0.2.3"]
        bad = ["Say how long CI takes", "fix: Show paths", "fix: show paths.", "fix:show paths", "update: x y", "fix: "]
        self.assertEqual(names.commits(good), [])
        self.assertEqual(len(names.commits(bad)), len(bad))

    def test_branches(self):
        for name in ["main", "", "fix/hook-says-trouble", "chore/release-0.2.3", "dependabot/cargo/serde-1"]:
            self.assertEqual(names.branch(name), [], name)
        for name in ["red-team", "Fix/paths", "fix/some_words", "feature/x", "fix/"]:
            self.assertTrue(names.branch(name), name)


if __name__ == "__main__":
    unittest.main()
