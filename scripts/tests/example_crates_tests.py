# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/example_crates.py, example-receipt.py and example-explore.py, without a
generation:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import importlib.util
import os
import pathlib
import subprocess
import sys
import tempfile
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "scripts"))


def load(file):
    """The script `file` as a module."""
    spec = importlib.util.spec_from_file_location(file.replace("-", "_"), ROOT / "scripts" / file)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


crates = load("example_crates.py")
explore = load("example-explore.py")


class Manifest(unittest.TestCase):
    """The manifest of the scratch workspace."""

    def setUp(self):
        self.root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")

    def test_the_members_are_the_crates_and_their_check_crates(self):
        read = tomllib.loads(crates.manifest(self.root, ["a", "a_bug"]))
        self.assertEqual(read["workspace"]["members"],
                         ["a", "a_check", "a_bug", "a_bug_check"])

    def test_the_paths_are_absolute_and_the_rest_is_the_repositorys(self):
        read, root = tomllib.loads(crates.manifest(self.root, ["a"])), tomllib.loads(self.root)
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
            crates.manifest("[workspace]\n", ["a"])


class Generator(unittest.TestCase):
    """The generator's commands."""

    def test_a_command_reads_the_folders_config_path_names_and_writes_into_the_scratch_folder(self):
        with tempfile.TemporaryDirectory() as tmp:
            example = pathlib.Path(tmp)
            (example / "config.path").write_text(
                "spec = s\nconfig = s/c\nlib = l\npaper = p\nout = o\n", encoding="utf-8")
            self.assertEqual(
                crates.generation("gen", tmp, "a_bug", "Bug.cfg", ["--skip_obligations"]),
                ["gen", "--multiple_out_files", "--skip_obligations", "--check_crate",
                 "--folder_out_name=a_bug", example / "s", example / "s/c/Bug.cfg",
                 example / ".receipt"])

    def test_a_run_without_a_generator_is_refused(self):
        env = {k: v for k, v in os.environ.items() if k != "ULTRASTATE_GENERATOR"}
        for file, args in [("example-receipt.py", ["example", "name"]),
                           ("example-explore.py", ["example", "name", "model.cfg"])]:
            with self.subTest(file):
                run = subprocess.run([sys.executable, ROOT / "scripts" / file, *args],
                                     env=env, capture_output=True, text=True, check=False)
                self.assertEqual(run.returncode, 2)
                self.assertIn("ULTRASTATE_GENERATOR names no generator", run.stderr)


class Violated(unittest.TestCase):
    """The claims an exploration reports violated."""

    def test_the_claims_of_a_complete_exploration(self):
        report = "mode: plain\nended: complete\nstates: 3\nviolated: {}\nverdict: fail\n"
        self.assertEqual(explore.violated(report.format("A, B")), ["A", "B"])
        self.assertEqual(explore.violated(report.format("none")), [])

    def test_none_of_one_that_did_not_complete(self):
        self.assertEqual(
            explore.violated("ended: at the bound of 9 states\nviolated: A\n"), [])
        self.assertEqual(explore.violated(""), [])


if __name__ == "__main__":
    unittest.main()
