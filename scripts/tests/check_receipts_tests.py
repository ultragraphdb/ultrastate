# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/check-receipts.sh and scripts/receipt_binary.py: the command lines they give
the binary `ultrastate_receipts`, whose own tests are those of the crate.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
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

# A binary that logs its arguments, one call a line, and exits with the next status in `codes`.
FAKE = """#!/bin/sh
echo "$@" >> "{folder}/calls"
code=$(head -n 1 "{folder}/codes" 2>/dev/null)
sed -i.old 1d "{folder}/codes" 2>/dev/null
exit "${{code:-0}}"
"""


class WrapperTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        fake = self.folder / "receipts"
        fake.write_text(FAKE.format(folder=self.folder), encoding="utf-8")
        fake.chmod(0o755)
        self.environment = {**os.environ, "ULTRASTATE_RECEIPTS": str(fake)}

    def main(self, *arguments, codes=()):
        (self.folder / "codes").write_text("".join(f"{code}\n" for code in codes),
                                           encoding="utf-8")
        done = subprocess.run([SCRIPTS / "check-receipts.sh", *arguments], cwd=self.folder,
                              env=self.environment, capture_output=True, text=True, check=False)
        calls = self.folder / "calls"
        found = calls.read_text(encoding="utf-8").splitlines() if calls.exists() else []
        calls.unlink(missing_ok=True)
        return done.returncode, found

    def test_without_options_it_checks_ultrastates_root(self):
        self.assertEqual(self.main(codes=[1]), (1, [f"check --root {SCRIPTS.parent}"]))

    def test_targets_print_the_matrix(self):
        self.assertEqual(self.main("--targets", "proofs"),
                         (0, [f"stale --targets proofs --root {SCRIPTS.parent}"]))
        self.assertEqual(self.main("--targets=all"),
                         (0, [f"stale --targets all --root {SCRIPTS.parent}"]))

    def test_another_root(self):
        self.assertEqual(self.main("--root", "/other"), (0, ["check --root /other"]))

    def test_adopt_comes_first_and_a_failure_ends_the_run(self):
        self.assertEqual(self.main("--adopt", "kept", "--targets", "all", "--root", "r"),
                         (0, ["adopt kept --root r", "stale --targets all --root r"]))
        self.assertEqual(self.main("--adopt", "kept", codes=[3]),
                         (3, [f"adopt kept --root {SCRIPTS.parent}"]))

    def test_a_command_line_it_does_not_take(self):
        for arguments in (["--targets", "some"], ["--root"], ["--other"], ["check"]):
            with self.subTest(arguments):
                self.assertEqual(self.main(*arguments), (2, []))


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
