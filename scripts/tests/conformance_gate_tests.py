# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of the report parser and the comparison in scripts/conformance-gate.py.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'

The reports are excerpts of TLC 2.19's and tla-rs's output.
"""
import importlib.util
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("conformance_gate", SCRIPTS / "conformance-gate.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)

PASS = """Progress(9) at 2026-12-13 16:34:14: 82 states generated (82 s/min), 25 distinct states found
Model checking completed. No error has been found.
82 states generated, 25 distinct states found, 0 states left on queue.
The depth of the complete state graph search is 9.
"""
INVARIANT = """Error: Invariant NotSolved is violated.
Error: The behavior up to this point is:
State 1: <Initial predicate>
/\\ big = 0
State 2: <FillBigJug line 68, col 18 to line 69, col 34 of module DieHard>
State 3: <BigToSmall line 97, col 15 to line 98, col 48 of module DieHard>
73 states generated, 14 distinct states found, 1 states left on queue.
The depth of the complete state graph search is 7.
"""
TEMPORAL_TLC = """Progress(2) at 2026-12-13 16:36:19: 696 states generated, 216 distinct states found, 0 states left on queue.
Error: Temporal properties were violated.
Error: The following behavior constitutes a counter-example:
State 1: <Initial predicate>
State 2: <BigNext line 23, col 12 to line 27, col 43 of module MCRealTimeHourClock>
State 3: Stuttering
696 states generated, 216 distinct states found, 0 states left on queue.
"""
TEMPORAL_TLA_RS = TEMPORAL_TLC.replace("Temporal properties were violated.",
                                       "Temporal property ErrorTemporal was violated.")
ACTION = """Error: Action property line 28, col 17 to line 28, col 29 of module abstract is violated.
State 1: <Initial predicate>
13 states generated, 12 distinct states found, 3 states left on queue.
"""
DEADLOCK = """Error: Deadlock reached.
Error: The behavior up to this point is:
State 1: <Initial predicate>
State 2: <Decide line 37, col 19 to line 39, col 66 of module TCommit>
85 states generated, 30 distinct states found, 3 states left on queue.
The depth of the complete state graph search is 5.
"""
BIG = "15,662,382 states generated, 3,085,868 distinct states found, 0 states left on queue.\n"


def row(**figures):
    base = dict(id="M", verdict="pass", property="-", distinct="25", generated="82", depth="9",
                trace="-")
    base.update(figures)
    return base


class ParseTests(unittest.TestCase):
    def test_a_pass(self):
        self.assertEqual(gate.parse(PASS), dict(verdict="pass", property=None, distinct="25",
                                                generated="82", depth="9", trace=None))

    def test_an_invariant_violation(self):
        self.assertEqual(gate.parse(INVARIANT), dict(verdict="invariant", property="NotSolved",
                                                     distinct="14", generated="73", depth="7",
                                                     trace="3"))

    def test_a_temporal_violation_in_both_wordings(self):
        tlc, tla_rs = gate.parse(TEMPORAL_TLC), gate.parse(TEMPORAL_TLA_RS)
        self.assertEqual((tlc["verdict"], tlc["property"]), ("temporal", None))
        self.assertEqual((tla_rs["verdict"], tla_rs["property"]), ("temporal", "ErrorTemporal"))
        self.assertEqual((tlc["distinct"], tlc["generated"], tlc["depth"], tlc["trace"]),
                         ("216", "696", None, "3"))

    def test_an_action_property_violation(self):
        found = gate.parse(ACTION)
        self.assertEqual(found["verdict"], "action property")
        self.assertEqual(found["property"], "line 28, col 17 to line 28, col 29 of module abstract")

    def test_a_deadlock(self):
        found = gate.parse(DEADLOCK)
        self.assertEqual((found["verdict"], found["property"], found["trace"], found["depth"]),
                         ("deadlock", None, "2", "5"))

    def test_counts_with_thousands_separators(self):
        found = gate.parse(BIG)
        self.assertEqual((found["distinct"], found["generated"]), ("3085868", "15662382"))

    def test_an_unrecognised_error_is_its_own_verdict(self):
        found = gate.parse("Error: Parsing or semantic analysis failed.\n")
        self.assertEqual(found["verdict"], "error: Parsing or semantic analysis failed.")

    def test_an_empty_report_reports_nothing(self):
        self.assertEqual(gate.parse(""), dict.fromkeys(gate.FIELDS))


class DifferencesTests(unittest.TestCase):
    def test_equal_figures_differ_in_nothing(self):
        self.assertEqual(gate.differences(row(), gate.parse(PASS)), [])

    def test_a_wrong_count_is_named(self):
        self.assertEqual(gate.differences(row(distinct="26"), gate.parse(PASS)),
                         ["M: distinct is 25, TLC recorded 26"])

    def test_a_missing_figure_is_named(self):
        self.assertEqual(gate.differences(row(trace="4"), gate.parse(PASS)),
                         ["M: trace not reported, TLC recorded 4"])

    def test_a_dash_is_not_compared(self):
        recorded = row(verdict="temporal", distinct="216", generated="696", depth="-", trace="3")
        self.assertEqual(gate.differences(recorded, gate.parse(TEMPORAL_TLA_RS)), [])

    def test_every_differing_field_is_named(self):
        named = [line.split()[1] for line in gate.differences(row(), gate.parse(DEADLOCK))]
        self.assertEqual(named, ["verdict", "distinct", "generated", "depth"])

    def test_the_fixture_differs_from_its_model_only_in_distinct(self):
        fixture = gate.load(gate.FIXTURE)
        self.assertGreater(len(fixture), 0)
        table = {r["id"]: r for r in gate.load(gate.TABLE)}
        for wrong in fixture:
            right = table[wrong["id"]]
            self.assertEqual([f for f in right if right[f] != wrong[f]], ["distinct"])


    def test_the_folders_of_every_row_hold_its_model(self):
        for recorded in gate.load(gate.TABLE):
            with self.subTest(recorded["id"]):
                folder, libraries = gate.folders(recorded)
                self.assertTrue((folder / recorded["spec"]).is_file())
                self.assertTrue((folder / recorded["config"]).is_file())
                self.assertTrue(all(library.is_dir() for library in libraries))

    def test_the_table_and_the_fixture_are_well_formed(self):
        self.assertEqual(gate.validate(gate.load(gate.TABLE), gate.TABLE), [])
        self.assertEqual(gate.validate(gate.load(gate.FIXTURE), gate.FIXTURE), [])

    def test_a_table_without_rows_is_malformed(self):
        self.assertEqual(gate.validate([], gate.FIXTURE),
                         ["conformance/fixtures/wrong-count.tsv: no rows"])

    def test_a_dashed_verdict_or_count_and_an_unknown_tier_are_named(self):
        bad = dict(row(verdict="-", distinct="-"), tier="CI")
        self.assertEqual(gate.validate([bad], gate.TABLE), [
            "conformance/expected.tsv: M: verdict is not recorded",
            "conformance/expected.tsv: M: distinct is not recorded",
            "conformance/expected.tsv: M: tier CI is none of ci, scheduled",
        ])

    def test_two_rows_of_one_id_are_named(self):
        rows = [dict(row(), tier="ci"), dict(row(), tier="ci")]
        self.assertEqual(gate.validate(rows, gate.TABLE),
                         ["conformance/expected.tsv: M: more than one row"])

    def test_the_committed_list_is_that_of_the_self_tests(self):
        self.assertEqual(gate.listed(), [])

    def test_the_committed_pins_agree(self):
        self.assertEqual(gate.pins(gate.CARGO.read_text(), gate.WORKFLOW.read_text()), [])

    def test_differing_or_missing_pins_are_named(self):
        cargo = 'tla-tools-eval = { git = "https://x", rev = "aaa111" }\n'
        self.assertEqual(gate.pins(cargo, "  TLA_RS_REV: bbb222\n"),
                         ["tla-rs pins disagree: Cargo.toml ['aaa111'], "
                          "conformance.yml TLA_RS_REV ['bbb222']"])
        self.assertEqual(gate.pins("", "  TLA_RS_REV: bbb222\n"),
                         ["tla-rs pins disagree: Cargo.toml none, "
                          "conformance.yml TLA_RS_REV ['bbb222']"])


if __name__ == "__main__":
    unittest.main()
