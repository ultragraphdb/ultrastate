# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/proof_records.py in a small checkout in a temporary folder:

    python3 -m unittest discover -s scripts/tests -p 'proof_records_tests.py'
"""
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
import proof_records  # noqa: E402
import receipts  # noqa: E402

PATHS = "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = paper\nout = out\n"


class RecordTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        self.example = self.root / "examples/e"
        for path, body in {
                "Cargo.toml": 'tla-tools-x = { git = "g", rev = "abc1" }\n',
                "scripts/proof-gate.py": 'TLAPM_REV = "def2"\n',
                "conformance/refused/proofs.txt": "# a note\nbad\tan error\n",
                "examples/e/config.path": PATHS,
                "examples/e/spec/S.tla": "S",
                "examples/e/spec/lib/L.tla": "L",
                "examples/e/proof/P.tla": "P",
                "examples/e/proof/PAssumptions.tla": "A",
                "examples/e/proof/PAssumptions.cfg": "C",
                "examples/e/proof/assumptions.txt": "P: 1 = 1",
                "examples/e/proof/README.md": "R"}.items():
            self.write(path, body)

    def write(self, path, body):
        (self.root / path).parent.mkdir(parents=True, exist_ok=True)
        (self.root / path).write_text(body, encoding="utf-8")

    def record(self, modules=("S", "L")):
        found = proof_records.sources(self.example, modules, self.root)
        receipts.write(proof_records.file_of(self.example),
                       proof_records.text_of("e", found, {"P": 7}, ["PAssumptions"]))

    def compare(self):
        return proof_records.compare(self.example, self.root)

    def assert_stale(self, *parts):
        status, problems = self.compare()
        self.assertEqual((status, len(problems)), ("stale", len(parts)), problems)
        for part, problem in zip(parts, problems):
            self.assertIn(part, problem)

    def test_an_example_without_a_proof_or_without_a_record(self):
        self.assertEqual(self.compare(), ("unchecked", []))
        self.assertEqual(proof_records.compare(self.root / "examples", self.root), ("none", []))

    def test_a_record_names_what_the_proofs_depend_on(self):
        self.record()
        self.assertEqual(self.compare(), ("current", []))
        text = proof_records.file_of(self.example).read_text(encoding="utf-8")
        sha = receipts.sha256
        self.assertEqual(receipts.named(text), [
            ("Proof", "P.tla", sha("P")), ("Proof", "PAssumptions.cfg", sha("C")),
            ("Proof", "PAssumptions.tla", sha("A")), ("Proof", "assumptions.txt", sha("P: 1 = 1")),
            ("Module", "L.tla", sha("L")), ("Module", "S.tla", sha("S")),
            ("Version", "tlapm", "def2"), ("Version", "tla-rs", "abc1"),
            ("Refused errors", "conformance/refused/proofs.txt", sha("# a note\nbad\tan error\n"))])
        self.assertIn("the one the repository pins, not a reading of the binary", text)

    def test_a_proof_without_assumptions_says_so(self):
        self.assertIn("rest on no assumption", proof_records.text_of("e", [], {"P": 1}, []))

    def test_each_change_makes_the_record_stale(self):
        self.record()
        for path, body, part in (
                ("examples/e/proof/P.tla", "P \\* c", "Proof `P.tla` differs"),
                ("examples/e/proof/PAssumptions.cfg", "D", "Proof `PAssumptions.cfg` differs"),
                ("examples/e/proof/assumptions.txt", "", "Proof `assumptions.txt` differs"),
                ("examples/e/spec/S.tla", "S \\* c", "Module `S.tla` differs"),
                ("examples/e/spec/lib/L.tla", "M", "Module `L.tla` differs"),
                ("Cargo.toml", 'tla-tools-x = { rev = "abc3" }\n', "Version `tla-rs` differs"),
                ("scripts/proof-gate.py", 'TLAPM_REV = "def4"\n', "Version `tlapm` differs"),
                ("conformance/refused/proofs.txt", "", "Refused errors `conformance/refused/")):
            with self.subTest(path):
                old = (self.root / path).read_text(encoding="utf-8")
                self.write(path, body)
                self.assert_stale(part)
                self.write(path, old)
                self.assertEqual(self.compare()[0], "current")

    def test_a_file_added_to_the_proofs(self):
        self.record()
        for name in ("New.tla", "New.cfg", "more/New.tla"):
            with self.subTest(name):
                self.write(f"examples/e/proof/{name}", "N")
                self.assert_stale(f"Proof `{name}` is not named")
                (self.example / "proof" / name).unlink()

    def test_an_added_list_of_assumptions(self):
        (self.example / "proof/assumptions.txt").unlink()
        self.record()
        self.write("examples/e/proof/assumptions.txt", "")
        self.assert_stale("Proof `assumptions.txt` is not named")

    def test_a_file_removed(self):
        self.record()
        for path, what in (("proof/P.tla", "Proof `P.tla`"), ("spec/S.tla", "Module `S.tla`")):
            with self.subTest(path):
                old = (self.example / path).read_text(encoding="utf-8")
                (self.example / path).unlink()
                self.assert_stale(f"{what} is not in the checkout")
                self.write(f"examples/e/{path}", old)

    def test_files_no_proof_rests_on_leave_the_record_current(self):
        self.record()
        for path in ("proof/README.md", "proof/notes.txt", "spec/Other.tla", "spec/config/M.cfg",
                     "out/e/src/lib.rs"):
            self.write(f"examples/e/{path}", "changed")
        self.assertEqual(self.compare(), ("current", []))

    def test_a_module_is_found_as_tlapm_finds_it(self):
        self.record()
        self.write("examples/e/spec/below/L.tla", "another L, below a folder tlapm searches")
        self.assertEqual(self.compare()[0], "current")
        self.write("examples/e/spec/L.tla", "another L, in the folder searched first")
        self.assert_stale("Module `L.tla` differs")

    def test_a_record_edited_by_hand(self):
        self.record()
        file = proof_records.file_of(self.example)
        whole = file.read_bytes()
        for what, body in {"a number": whole.replace(b"| 7 |", b"| 8 |"),
                           "a cut end": whole[:-20], "no hash": whole[:whole.rindex(b"Content")],
                           "line breaks": whole.replace(b"\n", b"\r\n"), "no text": b"\xff",
                           "a line below": whole + b"more\n"}.items():
            with self.subTest(what):
                file.write_bytes(body)
                status, problems = self.compare()
                self.assertEqual((status, len(problems)), ("edited", 1))

    def test_an_edit_counts_before_any_other_difference(self):
        self.record()
        file = proof_records.file_of(self.example)
        file.write_text(file.read_text(encoding="utf-8").replace("| 7 |", "| 8 |"), "utf-8")
        self.write("examples/e/spec/S.tla", "changed")
        self.assertEqual(self.compare()[0], "edited")

    def test_a_record_that_leaves_a_version_out(self):
        found = proof_records.sources(self.example, ["S", "L"], self.root)
        receipts.write(proof_records.file_of(self.example), proof_records.text_of(
            "e", [source for source in found if source[0] != "Version"], {"P": 7}, []))
        self.assert_stale("Version `tlapm` is not named", "Version `tla-rs` is not named")

    def test_paths_or_a_pin_that_cannot_be_read(self):
        self.record()
        self.write("Cargo.toml", "")
        self.assert_stale("pins 0 commits of tla-rs")
        self.write("examples/e/config.path", "spec")
        self.assert_stale("is not `<name> = <path>`")

    def test_what_changed_between_two_readings(self):
        before = proof_records.sources(self.example, ["S"], self.root)
        self.assertEqual(proof_records.changed(before, list(before)), [])
        self.write("examples/e/spec/S.tla", "T")
        after = proof_records.sources(self.example, ["S", "L"], self.root)
        self.assertEqual(proof_records.changed(before, after), ["Module `L.tla`", "Module `S.tla`"])


class CaseTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        self.file = self.root / "conformance/refused/proofs.txt"
        self.file.parent.mkdir(parents=True)

    def problems(self, body, cases=("a", "b"), folders=("a", "b")):
        self.file.write_text(body, encoding="utf-8")
        return proof_records.case_problems(cases, folders, self.root)

    def test_the_same_cases_in_all_three(self):
        self.assertEqual(self.problems("# a note\n\na\tone\nb\ttwo\n"), [])

    def test_a_case_missing_in_one_place(self):
        listed = "a\tone\nb\ttwo\n"
        self.assertEqual(self.problems("a\tone\n"), ["b is not in conformance/refused/proofs.txt"])
        self.assertEqual(self.problems(listed, cases=["a"]), ["b is not in the gate's REFUSALS"])
        self.assertEqual(self.problems(listed, folders=["a"]), ["b is not in the fixtures"])

    def test_a_line_that_is_not_a_case_and_its_error(self):
        for line in ("b", "b\t", "b\ttwo\tthree"):
            with self.subTest(line):
                self.assertEqual(len(self.problems(f"a\tone\n{line}\n")), 1)
        self.assertEqual(self.problems("a\tone\nb\ttwo\nb\tthree\n"),
                         ["conformance/refused/proofs.txt names b more than once"])

    def test_no_list(self):
        self.assertEqual(proof_records.case_problems(["a"], ["a"], self.root),
                         ["no conformance/refused/proofs.txt"])


if __name__ == "__main__":
    unittest.main()
