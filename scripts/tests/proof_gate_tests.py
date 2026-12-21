# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/tla_text.py and of what scripts/proof-gate.py decides without tlapm.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'

The reports are excerpts of tlapm's output. The gate's own self-tests run tlapm.
"""
import contextlib
import importlib.util
import io
import pathlib
import shutil
import sys
import tempfile
import types
import unittest
from unittest import mock

sys.dont_write_bytecode = True
SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("proof_gate", SCRIPTS / "proof-gate.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
text = gate.tla_text

OMITTED = '''Omitted proof at File "./M.tla", line 3, characters 3-9
File "./M.tla", line 1, character 1 to line 7, character 4:
[ERROR]: Proof incomplete in module "M": 0 missing, 1 omitted proof step(s).
File "./M.tla", line 1, character 1 to line 7, character 4:
[INFO]: All 2 obligations proved.
'''
FAILED = '''File "./M.tla", line 2, characters 1-7:
[ERROR]: Could not prove or check:
           1 + 1 = 3
File "./M.tla", line 1, character 1 to line 5, character 4:
[ERROR]: 1/1 obligation failed.
'''


class TextTests(unittest.TestCase):
    def test_comments_nest_and_strings_are_emptied(self):
        self.assertEqual(text.strip('a (* b (* c *) d *) e \\* f\ng "\\* h" i').split(),
                         ["a", "e", "g", '""', "i"])

    def test_a_comment_separates_words(self):
        self.assertEqual(text.assumptions(text.strip("ASSUME(* x *)Wrong == 1 = 2")),
                         ["Wrong == 1 = 2"])
        self.assertIn("Stated", text.names(text.strip("BY(* x *)Stated")))

    def test_a_module_tlapm_reads_otherwise_is_refused(self):
        head, end = "---- MODULE M ----\n", "====\n"
        self.assertEqual(text.module(head + "A == 1\n" + end)[1], [])
        for body, problem in (
                ("Notes (* open\n" + head + end, "text before the module's header"),
                (head + end + "still to PROVE", "text after the module's end"),
                (head + "A == 1\n", "no end of the module"),
                (head + 'T == TRUE (*{ by (prover:"z3") }*)\n' + end,
                 "a prover's instruction `(*{`"),
                (head + "---- MODULE N ----\n" + end + end, "a module inside the module"),
                (head + "AXIOM A == 1 = 2\n" + end,
                 "an AXIOM, which tla-rs does not evaluate; write ASSUME"),
                (head + "ASSUME P == LET\nk == 0\nIN k = 1\n" + end, "an assumption with LET")):
            self.assertIn(problem, text.module(body)[1], body)

    def test_a_comment_after_the_end_is_allowed(self):
        self.assertEqual(text.module("---- MODULE M ----\n====\n\\* note\n(* note *)\n")[1], [])

    def test_a_comment_keeps_its_line_breaks(self):
        self.assertEqual(text.strip("a (* b\nc *) d").count("\n"), 1)

    def test_imports(self):
        code = "EXTENDS Naturals, Base,\n  TLAPS\nV == INSTANCE Voting WITH x <- y\nINSTANCE Other"
        self.assertEqual(text.extended(code), {"Naturals", "Base", "TLAPS"})
        self.assertEqual(text.instantiated(code), {"Voting", "Other"})

    def test_theorems_of_every_keyword(self):
        code = "THEOREM A == 1\nLEMMA B == 1\nPROPOSITION C == 1\nCOROLLARY D == 1\nTHEOREM 1 = 1"
        self.assertEqual(text.theorems(code), {"A", "B", "C", "D"})

    def test_a_qualified_name_gives_each_part(self):
        self.assertEqual(text.names("BY V!Safe, <1>2 DEF Next"), {"BY", "V", "Safe", "DEF", "Next"})

    def test_assumptions_end_at_the_next_unit(self):
        for following in ("THEOREM T == 1", "Next == 1", "F(a, b) == 1", "-----", "=====",
                          "VARIABLE x", "ASSUME B == 2"):
            code = f"ASSUME A == /\\ x = 1\n            /\\ y = 2\n{following}\n"
            self.assertEqual(text.assumptions(code)[0], "A == /\\ x = 1 /\\ y = 2", following)

    def test_every_keyword_of_an_assumption(self):
        code = "ASSUME 1 = 1\nASSUMPTION B == 2 = 2\nAXIOM C == 3 = 3\n===="
        self.assertEqual(text.assumptions(code), ["1 = 1", "B == 2 = 2", "C == 3 = 3"])

    def test_a_premise_is_no_assumption(self):
        code = ("AXIOM A == 1 = 1\nASSUME B == 2 = 2\nLEMMA L ==\n  ASSUME NEW x,\n"
                "         ASSUME x = 1 PROVE x = 2\n  PROVE x = 3\n"
                "<1>1. SUFFICES ASSUME x = 4 PROVE x = 5\nASSUME C == 3 = 3\n====")
        self.assertEqual(text.assumptions(code), ["A == 1 = 1", "B == 2 = 2", "C == 3 = 3"])


class GateTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        (self.root / "proof").mkdir()
        (self.root / "spec").mkdir()

    def write(self, path, body):
        if path.endswith(".tla"):
            body = f"---- MODULE {pathlib.Path(path).stem} ----\n{body}\n====\n"
        (self.root / path).write_text(body)

    def proofs(self):
        proofs = gate.Proofs("p", self.root / "proof", [self.root / "spec"])
        codes, problems = gate.read_modules(proofs, {"TLAPS"})
        return proofs, codes, problems

    def test_the_pinned_version_only(self):
        self.assertIsNone(gate.version_problem(gate.TLAPM_REV[:7]))
        self.assertIsNone(gate.version_problem(gate.TLAPM_REV))
        for other in ("", "1.6.0", gate.TLAPM_REV[:6], "0123456", gate.TLAPM_REV[:7] + "-dirty"):
            problem = gate.version_problem(other)
            self.assertIn(f"`{other}`", problem)
            self.assertIn(gate.TLAPM_REV[:7], problem)

    def test_a_citation_of_a_proved_or_an_unproved_theorem(self):
        self.write("spec/S.tla", "THEOREM Stated == 1\n")
        self.write("proof/P.tla", "EXTENDS S, TLAPS\nV == INSTANCE S\nTHEOREM T == 1\nBY U, V!Stated")
        self.write("proof/Q.tla", "\\* Stated in a comment is no citation\nTHEOREM U == 1\nBY T")
        proofs, codes, problems = self.proofs()
        self.assertEqual(problems, [])
        self.assertEqual(gate.unproved_citations(proofs, codes),
                         ["P cites Stated, which S states without a checked proof"])

    def test_a_module_no_folder_holds(self):
        self.write("proof/P.tla", "EXTENDS Absent")
        self.assertEqual(self.proofs()[2], ["no module Absent"])

    def test_a_module_named_like_the_library(self):
        self.write("proof/TLAPS.tla", "THEOREM T == 1")
        self.assertEqual(self.proofs()[2], ["TLAPS is named like a module of TLAPS's library"])

    def test_assumptions_of_extended_modules_are_in_force(self):
        self.write("spec/S.tla", "ASSUME A == 1 = 1")
        self.write("spec/I.tla", "ASSUME B == 2 = 2")
        self.write("proof/P.tla", "EXTENDS S\nV == INSTANCE I")
        self.assertEqual(gate.assumption_problems(*self.proofs()[:2]),
                         ["undeclared assumption: S: A == 1 = 1",
                          "no model evaluates the assumptions of S"])
        self.write("proof/SAssumptions.tla", "EXTENDS S")
        self.write("proof/assumptions.txt", "# a note\n\nS:  A ==  1 = 1\n")
        self.assertEqual(gate.assumption_problems(*self.proofs()[:2]), [])
        self.write("proof/assumptions.txt", "S: A == 1 = 1\nS: C == 3\n")
        self.assertEqual(gate.assumption_problems(*self.proofs()[:2]),
                         ["assumptions.txt names what no proof assumes: S: C == 3"])

    def test_the_same_words_in_another_module_are_undeclared(self):
        self.write("spec/S.tla", "Limit == 1\nASSUME A == Limit = 1")
        self.write("proof/P.tla", "Limit == 0\nASSUME A == Limit = 1")
        self.write("proof/SAssumptions.tla", "EXTENDS S")
        self.write("proof/assumptions.txt", "S: A == Limit = 1")
        self.assertIn("undeclared assumption: P: A == Limit = 1",
                      gate.assumption_problems(*self.proofs()[:2]))

    def test_a_model_replaces_no_definition(self):
        self.write("proof/P.tla", "ASSUME A == 1 = 1")
        self.write("proof/PAssumptions.tla", "EXTENDS P")
        self.write("proof/PAssumptions.cfg", "CONSTANT Limit <- Other")
        self.write("proof/assumptions.txt", "P: A == 1 = 1")
        self.assertEqual(gate.assumption_problems(*self.proofs()[:2]),
                         ["PAssumptions.cfg replaces a definition"])

    def test_a_refusal_names_the_module_and_the_step(self):
        (self.root / "proof/M.tla").write_text("THEOREM T == 1 + 1 = 3\nOBVIOUS\n  OMITTED\n")
        self.assertEqual(gate.refusals(OMITTED, self.root / "proof"),
                         ["Omitted proof at M.tla:3: OMITTED"])
        self.assertEqual(gate.refusals(FAILED, self.root / "proof"),
                         ["not proved: M.tla:2: OBVIOUS"])

    def test_a_proved_report(self):
        report = '[INFO]: All 1 obligation proved.\n'
        self.assertEqual(gate.PROVED.findall(report), ["1"])
        self.assertEqual(gate.refusals(report, self.root), [])

    def test_the_example_with_proofs_is_found(self):
        found = {proofs.name: proofs.modules for proofs in gate.examples(gate.ROOT)}
        self.assertIn("SynodProof", found["paxos/paxos_single"])
        self.assertNotIn("SynodAssumptions", found["paxos/paxos_single"])

    def test_no_proof_is_left_out(self):
        found = gate.examples(gate.ROOT)
        self.assertEqual(gate.left_out(found, gate.ROOT), [])
        self.assertIn("SynodProof.tla is not checked", " ".join(gate.left_out([], gate.ROOT)))


class RunTests(unittest.TestCase):
    """What a run of the gate proves and records, in a checkout of two examples, with the prover,
    tla-rs and the search for both replaced."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve()
        self.write("Cargo.toml", 'tla-tools-x = { git = "g", rev = "abc1" }\n')
        self.write("scripts/proof-gate.py", f'TLAPM_REV = "{gate.TLAPM_REV}"\n')
        self.write("conformance/refused/proofs.txt", "bad\tan error\n")
        self.module("conformance/fixtures/proofs/bad/Bad.tla")
        for name in ("a", "b"):
            self.write(f"examples/{name}/config.path", "spec = spec\nconfig = spec/config\n"
                       "lib = spec/lib\npaper = paper\nout = out\n")
            self.module(f"examples/{name}/spec/S.tla", "EXTENDS Naturals, L")
            self.module(f"examples/{name}/spec/lib/L.tla")
            self.module(f"examples/{name}/proof/P.tla", "EXTENDS S, TLAPS")
            self.module(f"examples/{name}/proof/Q.tla")
        self.proved, self.failing, self.during = [], set(), lambda: None
        self.refuses = True
        self.find_tools = mock.Mock(return_value=("tlapm", "tla-rs", {"TLAPS", "Naturals"}))
        fixtures = self.root / "conformance/fixtures/proofs"
        patch = mock.patch.multiple(
            gate, ROOT=self.root, FIXTURES=fixtures, REFUSALS={"bad": "refused"},
            find_tools=self.find_tools, prove=self.prove, evaluate_assumptions=lambda *_: [])
        patch.start()
        self.addCleanup(patch.stop)

    def write(self, path, body):
        (self.root / path).parent.mkdir(parents=True, exist_ok=True)
        (self.root / path).write_text(body, encoding="utf-8")

    def module(self, path, body=""):
        self.write(path, f"---- MODULE {pathlib.Path(path).stem} ----\n{body}\n====\n")

    def prove(self, _tlapm, proofs, module, _args):
        outcome = types.SimpleNamespace(wall_s=1.0, peak_mb=1.0)
        if proofs.name == "fixture bad":
            return (["Bad: refused"] if self.refuses else []), 1, outcome
        self.proved.append(f"{proofs.name}/{module}")
        self.during()
        failed = [f"{module}: no"] if f"{proofs.name}/{module}" in self.failing else []
        return failed, {"P": 1200, "Q": 34}[module], outcome

    def run_gate(self, *options):
        """The exit status of the gate and its output; `self.proved` holds what it proved."""
        self.proved.clear()
        out = io.StringIO()
        with mock.patch.object(sys, "argv", ["proof-gate.py", "--jobs", "1", *options]), \
                contextlib.redirect_stdout(out):
            try:
                gate.main()
            except SystemExit as end:
                return end.code, out.getvalue()
        return 0, out.getvalue()

    def record(self, name):
        return self.root / "examples" / name / "proof/proof.receipt.md"

    def status(self, name):
        return gate.status_of(self.root / "examples" / name, self.root)

    def proved_examples(self):
        return sorted({name.split("/")[0] for name in self.proved})

    def test_a_passing_run_writes_a_current_record_of_each_example(self):
        self.assertEqual(self.run_gate()[0], 0)
        self.assertEqual(sorted(self.proved), ["a/P", "a/Q", "b/P", "b/Q"])
        self.assertEqual([self.status(name) for name in "ab"], [("current", [])] * 2)
        body = self.record("a").read_text(encoding="utf-8")
        self.assertEqual([(kind, name) for kind, name, _ in gate.named(body)],
                         [("Proof", "P.tla"), ("Proof", "Q.tla"), ("Module", "L.tla"),
                          ("Module", "S.tla"), ("Version", "tlapm"), ("Version", "tla-rs"),
                          ("Refused errors", "conformance/refused/proofs.txt")])
        for row in ("| `P` | 1,200 |", "| `Q` | 34 |", "| Total | 1,234 |"):
            self.assertIn(row, body)

    def test_a_second_proof_gives_the_same_record(self):
        self.run_gate()
        first = self.record("a").read_bytes()
        self.run_gate("--all")
        self.assertEqual(self.record("a").read_bytes(), first)

    def test_a_failing_example_keeps_its_record_and_the_other_gets_one(self):
        self.run_gate()
        old = self.record("a").read_bytes()
        self.record("b").unlink()
        self.module("examples/a/spec/S.tla", "EXTENDS Naturals, L\nNew == 1")
        self.failing = {"a/Q"}
        code, out = self.run_gate()
        self.assertEqual(code, 1)
        self.assertIn("a: Q: no", out)
        self.assertEqual(self.record("a").read_bytes(), old)
        self.assertEqual(self.status("b")[0], "current")

    def test_a_first_proof_that_fails_leaves_no_record(self):
        self.failing = {"a/P"}
        self.assertEqual(self.run_gate()[0], 1)
        self.assertFalse(self.record("a").exists())

    def test_only_what_is_not_current_is_proved(self):
        self.run_gate()
        self.module("examples/b/proof/Q.tla", "\\* a comment")
        code, out = self.run_gate()
        self.assertEqual((code, self.proved_examples()), (0, ["b"]))
        self.assertIn("a: the record is current", out)
        self.assertIn("b: Proof `Q.tla` differs", out)
        self.record("a").unlink()
        self.run_gate()
        self.assertEqual(self.proved_examples(), ["a"])

    def test_an_edited_record_is_written_again(self):
        self.run_gate()
        body = self.record("a").read_text(encoding="utf-8")
        self.record("a").write_text(body.replace("1,200", "1,201"), encoding="utf-8")
        self.run_gate("--recorded")
        self.assertEqual(self.proved_examples(), ["a"])
        self.assertEqual(self.record("a").read_text(encoding="utf-8"), body)

    def test_with_nothing_to_prove_the_gate_still_tests_itself(self):
        self.run_gate()
        code, out = self.run_gate()
        self.assertEqual((code, self.proved), (0, []))
        self.assertIn("self-test: refused: fixture bad: Bad: refused", out)
        self.refuses = False
        self.assertEqual(self.run_gate()[0], 1)

    def test_all_proves_every_example(self):
        self.run_gate()
        self.assertEqual(self.run_gate("--all")[0], 0)
        self.assertEqual(self.proved_examples(), ["a", "b"])

    def test_recorded_leaves_out_an_example_without_a_record(self):
        self.run_gate()
        self.record("a").unlink()
        self.module("examples/b/spec/S.tla")
        code, out = self.run_gate("--recorded")
        self.assertEqual((code, self.proved_examples()), (0, ["b"]))
        self.assertIn("a: no record, left out", out)
        self.assertIn("self-test: refused", out)
        self.assertFalse(self.record("a").exists())

    def test_recorded_with_nothing_stale_needs_no_tool(self):
        self.run_gate()
        self.record("a").unlink()
        self.find_tools.reset_mock()
        code, out = self.run_gate("--recorded")
        self.assertEqual((code, self.proved), (0, []))
        self.assertNotIn("self-test", out)
        self.find_tools.assert_not_called()

    def test_all_and_recorded_exclude_each_other(self):
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(self.run_gate("--all", "--recorded")[0], 2)

    def test_no_record_after_a_failed_self_test(self):
        self.refuses = False
        code, out = self.run_gate()
        self.assertEqual(code, 1)
        self.assertIn("self-test: bad was not refused", out)
        self.assertFalse(self.record("a").exists())

    def test_the_gate_fails_when_the_list_differs_from_its_cases(self):
        self.write("conformance/refused/proofs.txt", "bad\tan error\nother\tan error\n")
        code, out = self.run_gate()
        self.assertEqual(code, 1)
        self.assertIn("self-test: other is not in the fixtures", out)
        self.assertFalse(self.record("a").exists())

    def test_no_record_of_files_that_change_while_the_gate_runs(self):
        changes = {
            "Proof `P.tla`": lambda: self.module("examples/a/proof/P.tla", "EXTENDS S\nA == 1"),
            "Proof `R.tla`": lambda: self.module("examples/a/proof/R.tla"),
            "Module `L.tla`": lambda: self.module("examples/a/spec/lib/L.tla", "A == 1"),
            "Refused errors `conformance/refused/proofs.txt`":
                lambda: self.write("conformance/refused/proofs.txt", "bad\tother words\n")}
        for what, change in changes.items():
            with self.subTest(what):
                self.during = change
                code, out = self.run_gate("--all")
                self.assertEqual(code, 1)
                self.assertIn(f"a: no record: changed while the gate ran: {what}", out)
                self.assertFalse(self.record("a").exists())
                self.during = lambda: None
                (self.root / "examples/a/proof/R.tla").unlink(missing_ok=True)

    def test_a_pin_that_cannot_be_read_stops_the_gate_or_its_record(self):
        self.write("Cargo.toml", "")
        code, out = self.run_gate()
        self.assertEqual(code, "proof gate: Cargo.toml pins 0 commits of tla-rs, not one")
        self.write("Cargo.toml", 'tla-tools-x = { git = "g", rev = "abc1" }\n')
        self.during = lambda: self.write("Cargo.toml", "")
        code, out = self.run_gate()
        self.assertEqual(code, 1)
        self.assertIn("a: no record: Cargo.toml pins 0 commits of tla-rs, not one", out)
        self.assertFalse(self.record("a").exists())

    def test_an_example_with_a_module_left_out_gets_no_record(self):
        self.module("examples/a/proof/more/R.tla")
        code, out = self.run_gate()
        self.assertEqual(code, 1)
        self.assertIn("examples/a/proof/more/R.tla is not checked", out)
        self.assertFalse(self.record("a").exists())
        self.assertEqual(self.status("b")[0], "current")

    def other_root(self):
        """Another repository with one specification in `verify/c`, and the same list and pins."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        other = pathlib.Path(folder.name).resolve()
        shutil.copytree(self.root / "examples/a", other / "verify/c")
        for skipped in ("target", ".cache"):
            shutil.copytree(self.root / "examples/b", other / skipped / "b")
        (other / "conformance/refused").mkdir(parents=True)
        shutil.copy(self.root / gate.PROOFS, other / gate.PROOFS)
        (other / "conformance/pins").write_text(f"tla-rs = abc1\ntlapm = {gate.TLAPM_REV}\n",
                                                encoding="utf-8")
        return other

    def test_the_proofs_of_another_root_alone(self):
        other = self.other_root()
        code, out = self.run_gate("--root", str(other))
        self.assertEqual((code, sorted(self.proved)), (0, ["verify/c/P", "verify/c/Q"]), out)
        self.assertIn("self-test: refused: fixture bad: Bad: refused", out)
        self.assertEqual(gate.status_of(other / "verify/c", other), ("current", []))
        self.assertFalse(self.record("a").exists())
        self.module("examples/a/proof/more/R.tla")
        self.assertEqual(self.run_gate("--root", str(other))[0], 0)

    def test_another_root_with_a_module_left_out(self):
        other = self.other_root()
        (other / "verify/proof").mkdir()
        shutil.copy(other / "verify/c/proof/P.tla", other / "verify/proof")
        code, out = self.run_gate("--root", str(other))
        self.assertEqual(code, 1)
        self.assertIn("verify/proof/P.tla is not checked", out)

    def test_another_root_that_refuses_or_pins_otherwise_is_not_proved(self):
        other = self.other_root()
        (other / gate.PROOFS).write_text("# older\n", encoding="utf-8")
        (other / "conformance/pins").write_text("tla-rs = abc2\n", encoding="utf-8")
        code, out = self.run_gate("--root", str(other))
        self.assertEqual(code.split("\n"), [
            f"proof gate: {gate.PROOFS} in {other} differs from the one in {self.root}",
            f"proof gate: {other} pins tla-rs = abc2, {self.root} pins tla-rs = abc1",
            f"proof gate: {other}: conformance/pins pins 0 commits of tlapm, not one"])
        self.assertEqual((out, self.proved), ("", []))
        self.find_tools.assert_not_called()


class ListTests(unittest.TestCase):
    def test_the_list_the_fixtures_and_the_gate_hold_the_same_cases(self):
        folders = {folder.name for folder in gate.FIXTURES.iterdir() if folder.name != "spec"}
        self.assertEqual(gate.case_problems(gate.REFUSALS, folders, gate.ROOT), [])


class CaseTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        self.file = self.root / "conformance/refused/proofs.txt"
        self.file.parent.mkdir(parents=True)

    def problems(self, body, cases=("a", "b"), folders=("a", "b")):
        self.file.write_text(body, encoding="utf-8")
        return gate.case_problems(cases, folders, self.root)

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
        self.assertEqual(gate.case_problems(["a"], ["a"], self.root),
                         ["no conformance/refused/proofs.txt"])


class RecordTextTests(unittest.TestCase):
    def test_a_proof_without_assumptions_says_so(self):
        self.assertIn("rest on no assumption", gate.text_of("e", {"P": 1}, []))

    def test_the_sources_take_the_place_of_one_whole_line(self):
        lines = gate.text_of("e", {"P": 1}, ["PAssumptions"]).split("\n")
        self.assertEqual(lines.count(gate.SOURCES), 1)
        self.assertIn("in `PAssumptions`.", "\n".join(lines))

    def test_what_changed_between_two_readings(self):
        before = [("Module", "S.tla", "1"), ("Version", "tlapm", "a")]
        self.assertEqual(gate.changed(before, list(before)), [])
        after = [("Module", "S.tla", "2"), ("Module", "L.tla", "3"), ("Version", "tlapm", "a")]
        self.assertEqual(gate.changed(before, after), ["Module `L.tla`", "Module `S.tla`"])

    def test_the_named_lines_of_a_record(self):
        body = "# R\n- Proof `P.tla`: `1`\n- Core `c`: `2`\n - Module `M.tla`: `3`\n- Version `tlapm`: `a`\n"
        self.assertEqual(gate.named(body), [("Proof", "P.tla", "1"), ("Version", "tlapm", "a")])


if __name__ == "__main__":
    unittest.main()
