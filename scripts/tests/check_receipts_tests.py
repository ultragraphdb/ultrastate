# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/check-receipts.py and scripts/receipt_binary.py: the command lines they give
the binary `ultrastate_receipts`, whose own tests are those of the crate.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import importlib.util
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.dont_write_bytecode = True
SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(SCRIPTS))
import receipt_binary  # noqa: E402

spec = importlib.util.spec_from_file_location("check_receipts", SCRIPTS / "check-receipts.py")
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)


class WrapperTests(unittest.TestCase):
    def setUp(self):
        self.calls, self.codes = [], []
        patch = mock.patch.object(check.receipt_binary, "run", self.fake_run)
        patch.start()
        self.addCleanup(patch.stop)

    def fake_run(self, arguments, root):
        self.calls.append(([str(argument) for argument in arguments], root))
        return subprocess.CompletedProcess(arguments, self.codes.pop(0) if self.codes else 0)

    def main(self, *arguments):
        with self.assertRaises(SystemExit) as end:
            check.main(list(arguments), root=pathlib.Path("/r"))
        return end.exception.code

    def test_without_options_it_checks(self):
        self.codes = [1]
        self.assertEqual(self.main(), 1)
        self.assertEqual(self.calls, [(["check"], pathlib.Path("/r"))])

    def test_targets_print_the_matrix(self):
        self.assertEqual(self.main("--targets", "proofs"), 0)
        self.assertEqual(self.calls, [(["stale", "--targets", "proofs"], pathlib.Path("/r"))])

    def test_another_root(self):
        self.assertEqual(self.main("--root", "/other"), 0)
        self.assertEqual(self.calls, [(["check"], pathlib.Path("/other"))])

    def test_adopt_comes_first_and_a_failure_ends_the_run(self):
        self.assertEqual(self.main("--adopt", "kept", "--targets", "all"), 0)
        self.assertEqual([arguments for arguments, _ in self.calls],
                         [["adopt", str(pathlib.Path("kept").resolve())],
                          ["stale", "--targets", "all"]])
        self.calls.clear()
        self.codes = [1]
        self.assertEqual(self.main("--adopt", "kept"), 1)
        self.assertEqual(len(self.calls), 1)


class BinaryTests(unittest.TestCase):
    def setUp(self):
        receipt_binary.binary.cache_clear()
        self.addCleanup(receipt_binary.binary.cache_clear)

    def test_a_named_binary_runs_with_the_root_and_the_input(self):
        with tempfile.TemporaryDirectory() as folder:
            script = pathlib.Path(folder) / "receipts"
            script.write_text('#!/bin/sh\necho "$@"; cat\n', encoding="utf-8")
            script.chmod(0o755)
            with mock.patch.dict(os.environ, {"ULTRASTATE_RECEIPTS": str(script)}):
                done = receipt_binary.run(["status", "a.md"], "/r", "text", capture=True)
        self.assertEqual((done.returncode, done.stdout), (0, "status a.md --root /r\ntext"))

    def test_without_a_name_the_workspace_builds_it(self):
        with mock.patch.dict(os.environ, {}, clear=False) as environment, \
                mock.patch.object(receipt_binary.subprocess, "run") as cargo:
            environment.pop("ULTRASTATE_RECEIPTS", None)
            environment["CARGO_TARGET_DIR"] = "/t"
            self.assertEqual(receipt_binary.binary(), pathlib.Path("/t/debug/ultrastate_receipts"))
        self.assertEqual(cargo.call_args.args[0][:2], ["cargo", "build"])
        self.assertIn("ultrastate_receipts", cargo.call_args.args[0])


if __name__ == "__main__":
    unittest.main()
