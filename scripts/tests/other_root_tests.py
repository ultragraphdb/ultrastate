# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/other_root.py:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'

The tests of check-generated.py and proof-gate.py cover the lists and pins that differ.
"""
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
import other_root  # noqa: E402


class OtherRootTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)

    def test_the_files_outside_target_and_hidden_folders(self):
        for path in ("b/x.tla", "a/targets/x.tla", "x.tla", "x.cfg", "target/x.tla",
                     "a/target/x.tla", ".git/x.tla", "a/.old/x.tla"):
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text("", encoding="utf-8")
        found = [str(file.relative_to(self.root)) for file in other_root.files(self.root, "*.tla")]
        self.assertEqual(found, ["a/targets/x.tla", "b/x.tla", "x.tla"])
        self.assertEqual(other_root.files(self.root / "none", "*"), [])

    def test_the_examples_alone_in_ultrastate(self):
        other = self.root / "other"
        self.assertEqual(other_root.searched(self.root, self.root), self.root / "examples")
        self.assertEqual(other_root.searched(other, self.root), other)

    def test_ultrastate_does_not_differ_from_itself(self):
        self.assertEqual(other_root.differences(self.root, self.root, ["none"], ["none"]), [])


if __name__ == "__main__":
    unittest.main()
