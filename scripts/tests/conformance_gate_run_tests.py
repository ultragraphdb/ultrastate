# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of whole runs of scripts/conformance-gate.py in a small checkout with a stand-in for
tla-rs: the rows each run checks, and the receipt it writes.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
import record_text  # noqa: E402
from gate_checkout import GateCheckout  # noqa: E402

CI = ["TCommit", "PaxosCommit"]
TABLE = "conformance/expected.tsv"
FIRST = "conformance/m/First.report"


class Gate(unittest.TestCase):
    def setUp(self):
        self.checkout = GateCheckout(self)

    def passes(self, *args):
        code, out, calls = self.checkout.gate(*args)
        self.assertEqual(code, 0, out)
        return out, calls

    def fails(self, *args):
        code, out, calls = self.checkout.gate(*args)
        self.assertEqual(code, 1, out)
        self.assertIn("conformance gate failed", out)
        return out, calls


class Rows(Gate):
    """The rows a run checks."""

    def test_a_scheduled_row_is_skipped_while_its_entry_is_current(self):
        _, calls = self.passes()
        self.assertEqual(calls, CI + ["First", "Second"])
        self.assertEqual(self.checkout.entries(), ["First", "Second"])
        written = self.checkout.receipt.read_bytes()
        out, calls = self.passes()
        self.assertEqual(calls, CI)
        for name in ("First", "Second"):
            self.assertRegex(out, rf"skip  {name} +its entry in conformance/scheduled.receipt.md")
        self.assertIn("2 models agree with TLC's records, 2 skipped", out)
        self.assertEqual(self.checkout.receipt.read_bytes(), written)
        self.assertEqual(self.passes("--all")[1], CI + ["First", "Second"])
        self.assertEqual(self.checkout.receipt.read_bytes(), written)

    def test_only_the_changed_model_runs_again(self):
        self.passes()
        self.checkout.replace("conformance/m/First.cfg", "Spec\n", "Spec\n\\* A comment.\n")
        self.assertEqual(self.passes()[1], CI + ["First"])
        self.assertEqual(self.checkout.entries(), ["First", "Second"])
        self.assertEqual(self.passes()[1], CI)

    def test_the_tier_ci_checks_no_scheduled_row_and_writes_nothing(self):
        self.assertEqual(self.passes("--tier", "ci")[1], CI)
        self.assertIsNone(self.checkout.entries())

    def test_an_unknown_id_fails(self):
        out, _ = self.fails("--only", "Third")
        self.assertIn("Third: not in conformance/expected.tsv", out)


class Receipt(Gate):
    """The receipt a run writes."""

    def test_it_is_sealed_and_names_neither_the_run_nor_the_machine(self):
        self.passes()
        text = self.checkout.receipt.read_text(encoding="utf-8")
        self.assertTrue(record_text.sealed(text))
        self.assertIn("pass, 11 distinct states, 22 generated. Recorded by TLC.", text)
        self.assertIn("The version of `tla-rs` is the one `Cargo.toml` pins.", text)
        self.assertNotIn(str(self.checkout.root), text)

    def test_a_row_that_fails_gets_no_entry_and_the_others_do(self):
        self.checkout.replace(FIRST, "11 distinct", "10 distinct")
        out, _ = self.fails()
        self.assertIn("First: distinct is 10, TLC recorded 11", out)
        self.assertEqual(self.checkout.entries(), ["Second"])
        self.assertEqual(self.fails()[1], CI + ["First"])
        self.assertEqual(self.checkout.entries(), ["Second"])

    def test_a_current_row_that_fails_loses_its_entry(self):
        self.passes()
        self.checkout.replace(FIRST, "11 distinct", "10 distinct")
        self.fails("--all")
        self.assertEqual(self.checkout.entries(), ["Second"])

    def test_no_receipt_is_written_when_no_scheduled_row_passed(self):
        self.checkout.replace(FIRST, "11 distinct", "10 distinct")
        self.fails("--only", "First")
        self.assertIsNone(self.checkout.entries())

    def test_the_gate_itself_failing_writes_nothing(self):
        for path, old, new, problem in [
                ("conformance/fixtures/wrong-count.tsv", "\t35\t", "\t34\t",
                 "self-test: the fixture TCommit with a wrong distinct count was not refused"),
                ("tla-rs", "90 << 20", "1 << 20", "self-test: PaxosCommit under a 64 MB cap"),
                (TABLE, "\tci\there\tTLC\nPaxos", "\tCI\there\tTLC\nPaxos", "tier CI is none of"),
                ("Cargo.toml", "aaa111", "bbb222", "tla-rs pins disagree"),
                ("conformance/refused/gate.txt", "memory-cap\t", "time-cap\t",
                 "does not list: memory-cap")]:
            with self.subTest(problem):
                self.checkout = GateCheckout(self)
                self.checkout.replace(path, old, new)
                self.assertIn(problem, self.fails()[0])
                self.assertIsNone(self.checkout.entries())

    def test_chosen_rows_add_entries_but_lose_none(self):
        self.passes("--only", "TCommit")
        self.assertIsNone(self.checkout.entries())
        self.passes("--only", "First")
        self.assertEqual(self.checkout.entries(), ["First"])
        self.passes("--only", "Second")
        self.assertEqual(self.checkout.entries(), ["First", "Second"])
        written = self.checkout.receipt.read_bytes()
        self.checkout.write("conformance/m/First.cfg", "\\* Other.\n")
        out, _ = self.passes("--only", "Second")
        self.assertIn("not written, it would lose First", out)
        self.assertEqual(self.checkout.receipt.read_bytes(), written)

    def test_a_row_whose_files_change_during_the_run_gets_no_entry(self):
        self.checkout.write("conformance/m/First.hook", "echo '\\* Other.' >> First.cfg\n")
        out, _ = self.fails()
        self.assertIn("First: no entry: its files changed during the run", out)
        self.assertEqual(self.checkout.entries(), ["Second"])

    def test_a_row_that_changes_during_the_run_gets_no_entry(self):
        self.checkout.write("conformance/m/First.hook",
                            "sed 's/Second\\(.*\\)TLC/Second\\1TLC 2/' ../expected.tsv > ../new\n"
                            "mv ../new ../expected.tsv\n")
        out, _ = self.fails()
        self.assertIn("Second: no entry: its files changed during the run", out)
        self.assertEqual(self.checkout.entries(), ["First"])

    def test_a_list_or_pin_that_changes_during_the_run_stops_the_receipt(self):
        for file in ("../refused/gate.txt", "../../Cargo.toml"):
            with self.subTest(file):
                self.checkout = GateCheckout(self)
                change = "s/aaa111/ccc333/" if "Cargo" in file else "s/^# The/# These/"
                self.checkout.write("conformance/m/First.hook",
                                    f"sed '{change}' {file} > new\nmv new {file}\n")
                self.assertIn("not written, the pin of tla-rs or", self.fails()[0])
                self.assertIsNone(self.checkout.entries())

    def test_a_module_that_no_folder_holds_leaves_a_row_without_an_entry(self):
        (self.checkout.root / "conformance/lib/Shared.tla").unlink()
        out, _ = self.fails()
        self.assertIn("First: no entry: no module Shared", out)
        self.assertEqual(self.checkout.entries(), ["Second"])


if __name__ == "__main__":
    unittest.main()
