# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/spec_paths.py:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import spec_paths  # noqa: E402

WHOLE = "# A comment.\n\nspec = s\nconfig = s/c\nlib = l\npaper = p\nout = ../o\n"


class SpecPaths(unittest.TestCase):
    """The folders `config.path` names."""

    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.folder = pathlib.Path(scratch.name).resolve()

    def write(self, text):
        (self.folder / spec_paths.FILE).write_text(text, encoding="utf-8")

    def test_each_path_starts_at_the_files_folder(self):
        self.write(WHOLE)
        self.assertEqual(spec_paths.read(self.folder), {
            "spec": self.folder / "s", "config": self.folder / "s/c", "lib": self.folder / "l",
            "paper": self.folder / "p", "out": self.folder / "../o"})

    def test_the_nearest_file_above_is_found(self):
        self.assertIsNone(spec_paths.find(self.folder))
        self.write(WHOLE)
        self.assertEqual(spec_paths.find(self.folder / "a/b"), spec_paths.read(self.folder))

    def test_only_a_newline_ends_a_line(self):
        self.write("# a\x0cb\u2028c\n" + WHOLE)
        self.assertEqual(spec_paths.read(self.folder)["spec"], self.folder / "s")

    def test_a_line_that_names_no_folder_is_refused(self):
        for text, reason in [
                (WHOLE + "spec\n", "`spec` is not `<name> = <path>`"),
                (WHOLE + "spec =\n", "`spec =` is not `<name> = <path>`"),
                (WHOLE + "docs = d\n", "`docs` is none of spec, config, lib, paper, out"),
                (WHOLE + "spec = t\n", "`spec` is given twice"),
                (WHOLE.replace("lib = l\n", ""), "`lib` is missing")]:
            with self.subTest(reason):
                self.write(text)
                with self.assertRaises(ValueError) as refused:
                    spec_paths.read(self.folder)
                self.assertTrue(str(refused.exception).endswith(reason), refused.exception)

    def test_the_folders_of_every_example_exist(self):
        files = sorted((ROOT / "examples").glob("**/" + spec_paths.FILE))
        self.assertEqual(len(files), 8)
        for file in files:
            for name, folder in spec_paths.read(file.parent).items():
                self.assertTrue(folder.is_dir(), f"{file}: {name}")


if __name__ == "__main__":
    unittest.main()
