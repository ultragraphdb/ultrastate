# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/tla_text.py and of what scripts/proof-gate.py decides without tlapm.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'

The reports are excerpts of tlapm's output. The gate's own self-tests run tlapm.
"""
import importlib.util
import pathlib
import sys
import tempfile
import unittest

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
        found = {proofs.name: proofs.modules for proofs in gate.examples()}
        self.assertIn("SynodProof", found["paxos/paxos_single"])
        self.assertNotIn("SynodAssumptions", found["paxos/paxos_single"])

    def test_no_proof_is_left_out(self):
        found = gate.examples()
        self.assertEqual(gate.left_out(found), [])
        self.assertIn("SynodProof.tla is not checked", " ".join(gate.left_out([])))


if __name__ == "__main__":
    unittest.main()
