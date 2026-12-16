# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/check-generated.py on the committed crates, without a generator:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import os
import pathlib
import subprocess
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent


def check(*folders):
    """The exit code and the output of a run on `folders`, which regenerates nothing."""
    env = {k: v for k, v in os.environ.items() if k != "ULTRASTATE_GENERATOR"}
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


if __name__ == "__main__":
    unittest.main()
