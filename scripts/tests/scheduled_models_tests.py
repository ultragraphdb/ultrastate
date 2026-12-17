# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/scheduled_models.py in a small checkout, without tla-rs:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
import receipts  # noqa: E402
import scheduled_models as models  # noqa: E402
from gate_checkout import GateCheckout  # noqa: E402

TABLE = "conformance/expected.tsv"
BOTH = ["First", "Second"]


class Compare(unittest.TestCase):
    """Whether the receipt is current after a change to the checkout."""

    def setUp(self):
        self.checkout = GateCheckout(self)
        self.record(BOTH)

    def record(self, ids):
        receipts.write(self.checkout.receipt,
                       models.text_of(models.Checkout(self.checkout.root), ids))

    def compare(self):
        return models.compare(self.checkout.root)

    def stale(self, *problems):
        """The stale ids of a receipt that must be stale for `problems`, parts of the sentences."""
        status, found, ids = self.compare()
        self.assertEqual((status, len(found)), ("stale", len(problems)), found)
        for part, sentence in zip(problems, found):
            self.assertIn(part, sentence)
        return ids

    def test_current(self):
        self.assertEqual(self.compare(), ("current", [], []))

    def test_missing(self):
        self.checkout.receipt.unlink()
        self.assertEqual(self.compare(),
                         ("missing", ["conformance/scheduled.receipt.md does not exist"], BOTH))

    def test_edited(self):
        self.checkout.replace("conformance/scheduled.receipt.md", "11 distinct", "10 distinct")
        status, problems, ids = self.compare()
        self.assertEqual((status, ids), ("edited", BOTH))
        self.assertIn("its text does not have the SHA-256", problems[0])

    def test_a_changed_row(self):
        self.checkout.replace(TABLE, "\t11\t", "\t10\t")
        self.assertEqual(self.stale("First: Row `First` differs"), ["First"])

    def test_a_row_of_the_other_tier_changes_nothing(self):
        self.checkout.replace(TABLE, "\t34\t", "\t33\t")
        self.assertEqual(self.compare()[0], "current")

    def test_a_changed_configuration(self):
        self.checkout.write("examples/second/spec/config/Second.cfg", "")
        self.assertEqual(self.stale("Second: Configuration `Second.cfg` differs"), ["Second"])

    def test_a_comment_in_a_module_that_the_model_extends(self):
        self.checkout.replace("conformance/lib/Shared.tla", "====", "\\* A comment.\n====")
        self.assertEqual(self.stale("First: Module `Shared.tla` differs"), ["First"])

    def test_a_module_found_in_an_earlier_folder(self):
        self.checkout.write("conformance/m/Shared.tla", "---- MODULE Shared ----\nA == 1\n====\n")
        self.assertEqual(self.stale("First: Module `Shared.tla` differs"), ["First"])

    def test_a_further_module(self):
        self.checkout.replace("conformance/m/First.tla", "Shared", "Shared, TCommit")
        self.assertEqual(self.stale("First: Module `First.tla` differs",
                                    "First: Module `TCommit.tla` is not named"), ["First"])

    def test_a_file_that_is_gone(self):
        for path, problem in [
                ("conformance/lib/Shared.tla", "First: no module Shared"),
                ("conformance/m/First.cfg", "First: no file conformance/m/First.cfg")]:
            with self.subTest(path):
                self.setUp()
                (self.checkout.root / path).unlink()
                self.assertEqual(self.stale(problem), ["First"])

    def test_another_tla_rs(self):
        self.checkout.replace("Cargo.toml", "aaa111", "bbb222")
        self.assertEqual(self.stale("Version `tla-rs` differs"), BOTH)

    def test_another_list_of_refused_errors(self):
        self.checkout.write(receipts.GATE, "")
        self.assertEqual(self.stale("Refused errors `conformance/refused/gate.txt` differs"), BOTH)

    def test_a_row_without_an_entry(self):
        self.record(["Second"])
        self.assertEqual(self.stale("First: no entry"), ["First"])

    def test_an_entry_whose_row_is_not_scheduled(self):
        self.checkout.replace(TABLE, "scheduled\there\tTLC\nSecond", "ci\there\tTLC\nSecond")
        self.assertEqual(self.stale("First: an entry, but no scheduled row"), [])


class Text(unittest.TestCase):
    """The text of the receipt."""

    def test_the_entry_of_a_violation_names_every_recorded_figure(self):
        row = dict(id="M", spec="M.tla", config="M.cfg", dir="d", verdict="invariant",
                   property="Safe", distinct="1234", generated="5678", depth="7", trace="6",
                   reference="TLC 2.19")
        self.assertIn("`M.tla` with `M.cfg` of `d`: invariant, Safe, 1,234 distinct states, 5,678 "
                      "generated, depth 7, a counterexample of 6 states. Recorded by TLC 2.19.",
                      models.entry(row, []))

    def test_the_hash_of_a_row_is_that_of_its_line(self):
        checkout = GateCheckout(self)
        text = (checkout.root / TABLE).read_text(encoding="utf-8")
        line = next(line for line in text.split("\n") if line.startswith("First\t"))
        self.assertEqual(models.Checkout(checkout.root).entries["First"][0],
                         ("Row", "First", receipts.sha256(line)))

    def test_the_committed_table_names_files_that_exist(self):
        checkout = models.Checkout()
        self.assertEqual(checkout.unread, {})
        self.assertGreater(len(checkout.entries), 0)


if __name__ == "__main__":
    unittest.main()
