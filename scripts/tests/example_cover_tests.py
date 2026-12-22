# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/example-cover.py in a small checkout, with stand-ins for the generator, cargo
and the covering search:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SCRIPTS = ("example-cover.py", "example_crates.py", "exploration_record.py", "receipt_binary.py",
           "spec_paths.py", "watchdog.py")
MANIFEST = """[package]
name = "m_cover"

[dependencies]
m = { path = "../out/m" }
m_check = { path = "../out/m_check" }
"""
CARGO = """#!/bin/sh
mkdir -p "$CARGO_TARGET_DIR/release"
cp "{root}/search" "$CARGO_TARGET_DIR/release/m_cover"
"""


class Cover(unittest.TestCase):
    """The checkout, with one example `e` whose core is `m`."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve()
        for name in SCRIPTS:
            self.program(f"scripts/{name}", (ROOT / "scripts" / name).read_text(encoding="utf-8"))
        self.write("Cargo.toml", '[workspace]\nmembers = ["a"]\n')
        self.write("Cargo.lock", "")
        self.write("e/config.path",
                   "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = paper\nout = out\n")
        self.write("e/cover/Cargo.toml", MANIFEST)
        self.write("e/cover/src/main.rs", "fn main() {}\n")
        self.program("gen", f'#!/bin/sh\necho "gen $*" >> "{self.root}/calls"\n')
        self.program("bin/cargo", CARGO.format(root=self.root))
        self.search("none", 0)

    def write(self, path, text):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def program(self, path, text):
        self.write(path, text)
        (self.root / path).chmod(0o755)

    def search(self, violated, status):
        """Writes the stand-in for the search, which reports `violated` and ends with `status`."""
        self.program("search", f'#!/bin/sh\necho "search $*" >> "{self.root}/calls"\n'
                               f'echo "violated: {violated}"\nexit {status}\n')

    def run_script(self, *args):
        """The exit code and the output of the script, and the programs' calls."""
        self.write("calls", "")
        env = {**os.environ, "PATH": f"{self.root / 'bin'}:{os.environ['PATH']}",
               "ULTRASTATE_GENERATOR": str(self.root / "gen"),
               "CARGO_TARGET_DIR": str(self.root / "target")}
        run = subprocess.run([sys.executable, self.root / "scripts/example-cover.py", "e", "big",
                              "Big.cfg", *args], env=env, capture_output=True, text=True,
                             check=False)
        calls = (self.root / "calls").read_text(encoding="utf-8").splitlines()
        return run.returncode, run.stdout + run.stderr, calls

    def test_the_search_is_built_against_the_generated_crates(self):
        code, out, calls = self.run_script("--threads=3", "--compare")
        self.assertEqual(code, 0, out)
        self.assertIn(" --skip_obligations ", calls[0])
        self.assertEqual(calls[1:], ["search --compare --threads=3"])
        folder = self.root / "e/.receipt"
        given = tomllib.loads((folder / "m_cover/Cargo.toml").read_text(encoding="utf-8"))
        self.assertEqual(given["dependencies"], {
            "m": {"path": "../big", "package": "big"},
            "m_check": {"path": "../big_check", "package": "big_check"}})
        members = tomllib.loads((folder / "Cargo.toml").read_text(encoding="utf-8"))
        self.assertEqual(members["workspace"]["members"], ["big", "big_check", "m_cover"])
        self.assertTrue((folder / "m_cover/src/main.rs").is_file())

    def test_a_violated_claim_fails_the_run(self):
        self.search("Safe", 1)
        self.assertEqual(self.run_script()[0], 1)

    def test_a_search_that_fails_fails_the_run(self):
        self.search("none", 2)
        self.assertEqual(self.run_script()[0], 2)
        self.search("Safe", 2)
        self.assertNotEqual(self.run_script("--violates=Safe")[0], 0)

    def test_a_model_that_must_fail(self):
        for violated, status, passes in (("Safe", 1, True), ("Agreed, Safe", 1, True),
                                         ("Agreed", 1, False), ("Safer", 1, False),
                                         ("none", 0, False)):
            with self.subTest(violated):
                self.search(violated, status)
                self.assertEqual(self.run_script("--violates=Safe")[0] == 0, passes)

    def test_a_manifest_without_the_lines_is_refused(self):
        for lost in ('m = { path = "../out/m" }\n', 'm_check = { path = "../out/m_check" }\n'):
            with self.subTest(lost):
                self.write("e/cover/Cargo.toml", MANIFEST.replace(lost, ""))
                code, _, calls = self.run_script()
                self.assertNotEqual(code, 0)
                self.assertFalse(any(call.startswith("search") for call in calls))


if __name__ == "__main__":
    unittest.main()
