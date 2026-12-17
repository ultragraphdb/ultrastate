# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/receipts.py:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import hashlib
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import receipts  # noqa: E402

HEADER = "// GENERATED CODE. DO NOT EDIT\n//\n// Generator: g\n\n"
SEALED = "# α\n\n"


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


class Scratch(unittest.TestCase):
    """A test with an empty folder."""

    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.folder = pathlib.Path(scratch.name).resolve()

    def write(self, path, text):
        file = self.folder / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")
        return file


class Text(Scratch):
    """The lines of a receipt and the hash of its text."""

    def test_each_kind_is_named_in_its_form_alone(self):
        things = [(kind, f"n{at}", f"v{at}") for at, kind in enumerate(receipts.KINDS)]
        lines = [receipts.line(*thing) for thing in things]
        self.assertEqual(lines[0], "- Configuration `n0`: `v0`")
        others = ["- Parser: `tla-rs` at `f1`", " - Core `c`: `v`", "- Core `c`: `v`.",
                  "- Crate `c`: `v`"]
        self.assertEqual(receipts.named("\n".join(lines + others)), things)

    def test_a_sealed_text_is_not_edited(self):
        text = receipts.sealed(SEALED)
        self.assertEqual(text, f"# α\n\nContent: {digest(SEALED)}\n")
        self.assertIsNone(receipts.edited(text))
        with self.assertRaises(ValueError):
            receipts.sealed("no line break")

    def test_every_edit_of_a_sealed_text_is_seen(self):
        text = receipts.sealed("# a\n\nbody\n\n")
        last = "its last line holds no SHA-256 of its text"
        other = "its text does not have the SHA-256 its last line holds"
        for edit, reason in [(text.replace("body", "bodY"), other), ("x" + text, other),
                             (text + "\n", last), (text[:-1], last), ("", last),
                             (text.replace("Content: ", " Content: "), last),
                             (text + text.splitlines()[-1] + "\n", other)]:
            with self.subTest(edit):
                self.assertEqual(receipts.edited(edit), reason)

    def test_a_receipt_is_written_whole(self):
        file = self.write("a.receipt.md", "old")
        receipts.write(file, "new\n")
        self.assertEqual(file.read_text(encoding="utf-8"), receipts.sealed("new\n"))
        self.assertEqual([each.name for each in self.folder.iterdir()], ["a.receipt.md"])

    def test_a_difference_names_both_values(self):
        text = "\n".join(receipts.line(receipts.MODULE, name, value * 64)
                         for name, value in [("A.tla", "a"), ("B.tla", "b"), ("C.tla", "c")])
        now = {"A.tla": "a" * 64, "B.tla": "d" * 64, "C.tla": None}
        self.assertEqual(receipts.differences(text, lambda _, name: now[name]), [
            f"Module `B.tla` differs: the receipt names {'b' * 12}, the checkout has {'d' * 12}",
            "Module `C.tla` is not in the checkout"])


class Core(Scratch):
    """The hash of a generated crate."""

    def crate(self, header=HEADER):
        self.write("c/Cargo.toml", header.replace("//", "#") + "[package]\n")
        self.write("c/src/lib.rs", header + "//! Doc.\npub mod a;\n")
        self.write("c/src/a/mod.rs", header + "pub struct A;\n")
        self.write("c/tests/t.rs", header + "fn t() {}\n")
        return self.folder / "c"

    def test_the_code_starts_below_the_leading_comments_and_blank_lines(self):
        for text, code in [(HEADER + "a\n\n// b\n", "a\n\n// b\n"), ("a\n", "a\n"), ("a", "a\n"),
                           ("//! Doc.\n", "//! Doc.\n"), ("#![no_std]\n", "#![no_std]\n"),
                           ("# a\n#\n\n\n[b]\n", "[b]\n")]:
            with self.subTest(text):
                self.assertEqual(receipts.code_of(text), code)

    def test_the_hash_is_over_one_line_for_each_file_in_the_order_of_the_paths(self):
        lines = [(digest("[package]\n"), "Cargo.toml"), (digest("pub struct A;\n"), "src/a/mod.rs"),
                 (digest("//! Doc.\npub mod a;\n"), "src/lib.rs"),
                 (digest("fn t() {}\n"), "tests/t.rs")]
        self.assertEqual(receipts.core_sha256(self.crate()),
                         digest("".join(f"{value}  {path}\n" for value, path in lines)))

    def test_a_header_does_not_count_and_the_code_the_path_and_each_file_do(self):
        crate = self.crate()
        before = receipts.core_sha256(crate)
        self.crate(HEADER.replace("g", "another generator\n// of two lines"))
        self.assertEqual(receipts.core_sha256(crate), before)
        (crate / "README.md").write_text("not of the crate's code")
        self.assertEqual(receipts.core_sha256(crate), before)
        seen = {before}
        self.write("c/src/a/mod.rs", HEADER + "pub struct B;\n")
        seen.add(receipts.core_sha256(crate))
        (crate / "tests/t.rs").rename(crate / "tests/u.rs")
        seen.add(receipts.core_sha256(crate))
        self.write("c/src/b.rs", "")
        seen.add(receipts.core_sha256(crate))
        self.assertEqual(len(seen), 4)

    def test_a_folder_without_a_manifest_is_no_crate(self):
        self.assertIsNone(receipts.core_sha256(self.folder))
        self.assertIsNone(receipts.sha256_of(self.folder / "none"))


class Modules(Scratch):
    """The modules a model reaches."""

    def test_each_module_comes_from_the_first_folder_that_holds_it(self):
        root = self.write("m/Root.tla", "---- MODULE Root ----\nEXTENDS Integers, Lib\n"
                                        "I == INSTANCE Inner\n====\n")
        self.write("l/Lib.tla", "---- MODULE Lib ----\nEXTENDS Deep\n====\n")
        self.write("l/b/Deep.tla", "---- MODULE Deep ----\n====\n")
        self.write("l/a/Deep.tla", "---- MODULE Deep ----\n====\n")
        self.write("m/Inner.tla", "---- MODULE Inner ----\n====\n")
        self.write("l/Inner.tla", "---- MODULE Inner ----\n====\n")
        folders = [self.folder / "m", self.folder / "none", self.folder / "l"]
        found = receipts.modules(root, folders)
        self.assertEqual({name: file.relative_to(self.folder).as_posix()
                          for name, file in found.items()},
                         {"Root": "m/Root.tla", "Inner": "m/Inner.tla", "Lib": "l/Lib.tla",
                          "Deep": "l/a/Deep.tla"})
        with self.assertRaises(ValueError) as refused:
            receipts.modules(root, folders[:1])
        self.assertTrue(str(refused.exception).startswith("no module Lib in "))


class Pins(Scratch):
    """The versions and the lists of the checkout."""

    def test_the_workspace_pins_one_tla_rs_and_the_gate_one_tlapm(self):
        self.assertRegex(receipts.tla_rs_pin(), r"\A[0-9a-f]{40}\Z")
        self.assertRegex(receipts.tlapm_pin(), r"\A[0-9a-f]{40}\Z")

    def test_no_pin_and_two_pins_are_refused(self):
        pin = 'tla-tools-{} = {{ git = "u", rev = "{}" }}\n'
        for text in ["", pin.format("a", "1") + pin.format("b", "2")]:
            self.write("Cargo.toml", text)
            with self.assertRaises(ValueError):
                receipts.tla_rs_pin(self.folder)
        self.write("Cargo.toml", pin.format("a", "1") + pin.format("b", "1"))
        self.assertEqual(receipts.tla_rs_pin(self.folder), "1")
        self.write("scripts/proof-gate.py", "TLAPM = 1\n")
        with self.assertRaises(ValueError):
            receipts.tlapm_pin(self.folder)

    def test_a_list_gives_the_fields_of_each_error(self):
        self.write(receipts.CHECKS, "# a\tcomment\n\nc\tk\tan error\n  \nc\tk\tanother\n")
        self.assertEqual(receipts.refused(receipts.CHECKS, self.folder),
                         [("c", "k", "an error"), ("c", "k", "another")])


if __name__ == "__main__":
    unittest.main()
