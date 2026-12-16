# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/check-generated.py on the committed crates, without a generator:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import importlib.util
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent


def check(*folders, generator=None):
    """The exit code and the output of a run on `folders`, which regenerates with `generator`, or
    nothing without one."""
    env = {k: v for k, v in os.environ.items() if k != "ULTRASTATE_GENERATOR"}
    if generator:
        env["ULTRASTATE_GENERATOR"] = str(generator)
    run = subprocess.run([sys.executable, ROOT / "scripts/check-generated.py", *folders],
                         env=env, capture_output=True, text=True)
    return run.returncode, run.stdout


class Folders(unittest.TestCase):
    """The crates a run checks."""

    def test_every_crate_without_a_folder(self):
        code, out = check()
        self.assertEqual(code, 0, out)
        for name in ("paxos_single", "paxos_single_check", "paxos_multi", "paxos_multi_check"):
            self.assertIn(f"/out/{name}: ", out)

    def test_only_the_crates_below_a_folder(self):
        code, out = check("examples/paxos/paxos_single")
        self.assertEqual(code, 0, out)
        self.assertIn("/out/paxos_single: ", out)
        self.assertIn("/out/paxos_single_check: ", out)
        self.assertNotIn("paxos_multi", out)

    def test_a_folder_without_a_generated_crate_fails(self):
        code, out = check("examples/paxos/paxos_single", "examples/paxos/paxos_sing")
        self.assertEqual(code, 1, out)
        self.assertIn("no generated crates under examples/paxos/paxos_sing\n", out)

    def test_one_crate_of_a_command_that_writes_two(self):
        out_folder = ROOT / "examples/paxos/paxos_single/out"
        with tempfile.TemporaryDirectory() as tmp:
            generator = pathlib.Path(tmp) / "gen"
            generator.write_text("#!/bin/sh\nfor to; do :; done\n"
                                 f"cp -R '{out_folder}/paxos_single' "
                                 f"'{out_folder}/paxos_single_check' \"$to\"\n", encoding="utf-8")
            generator.chmod(0o755)
            code, out = check("examples/paxos/paxos_single/out/paxos_single", generator=generator)
        self.assertEqual(code, 0, out)
        self.assertIn("hashes and regeneration match", out)
        self.assertNotIn("paxos_single_check", out)


class Regeneration(unittest.TestCase):
    """What a run with a generator compares."""

    def setUp(self):
        spec = importlib.util.spec_from_file_location("check_generated",
                                                      ROOT / "scripts/check-generated.py")
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)

    def test_a_crate_below_no_paths_file_is_a_problem(self):
        with tempfile.TemporaryDirectory() as tmp:
            crate = pathlib.Path(tmp) / "out" / "core"
            crate.mkdir(parents=True)
            problems = self.module.check_regenerated("gen spec M.cfg out", [crate], "unused")
        self.assertEqual(problems, {crate: ["Cargo.toml: no config.path above the crate"]})

    def test_the_command_of_another_program_is_a_problem(self):
        crate = pathlib.Path("core")
        problems = self.module.check_regenerated("cp a b", [crate], "unused")
        self.assertEqual(problems, {crate: ["Cargo.toml: a command for cp, not gen"]})


if __name__ == "__main__":
    unittest.main()
