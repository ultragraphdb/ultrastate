# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/larger-receipt.py, without a generation:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import importlib.util
import os
import pathlib
import subprocess
import sys
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SCRIPT = ROOT / "scripts/larger-receipt.py"
SPEC = importlib.util.spec_from_file_location("larger_receipt", SCRIPT)
larger = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(larger)


class Manifest(unittest.TestCase):
    """The manifest of the scratch workspace."""

    def setUp(self):
        self.root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")

    def test_the_members_are_the_crates_and_their_check_crates(self):
        read = tomllib.loads(larger.manifest(self.root, ["a", "a_bug"]))
        self.assertEqual(read["workspace"]["members"],
                         ["a", "a_check", "a_bug", "a_bug_check"])

    def test_the_paths_are_absolute_and_the_rest_is_the_repositorys(self):
        read, root = tomllib.loads(larger.manifest(self.root, ["a"])), tomllib.loads(self.root)
        for name, given in root["workspace"]["dependencies"].items():
            found = read["workspace"]["dependencies"][name]
            if isinstance(given, dict) and "path" in given:
                given = {**given, "path": str(ROOT / given["path"])}
                self.assertTrue((pathlib.Path(found["path"]) / "Cargo.toml").is_file(), name)
            self.assertEqual(found, given)
        self.assertEqual(read["workspace"]["lints"], root["workspace"]["lints"])
        self.assertEqual(read["profile"], root["profile"])

    def test_a_manifest_without_members_is_refused(self):
        with self.assertRaises(ValueError):
            larger.manifest("[workspace]\n", ["a"])


class Generator(unittest.TestCase):
    """The generator's path."""

    def test_a_run_without_a_generator_is_refused(self):
        env = {k: v for k, v in os.environ.items() if k != "ULTRASTATE_GENERATOR"}
        run = subprocess.run([sys.executable, SCRIPT, "example", "name", "a.cfg", "b.cfg"],
                             env=env, capture_output=True, text=True)
        self.assertEqual(run.returncode, 2)
        self.assertIn("ULTRASTATE_GENERATOR names no generator", run.stderr)


if __name__ == "__main__":
    unittest.main()
