# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/scheduled_models.py in a small checkout, without tla-rs; the binary
`ultrastate_receipts` compares the receipt, and its own tests hold the reasons it gives:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
import receipt_binary  # noqa: E402
import record_text  # noqa: E402
import scheduled_models as models  # noqa: E402
from gate_checkout import GateCheckout  # noqa: E402

TABLE = "conformance/expected.tsv"
BOTH = ["First", "Second"]


class Stale(unittest.TestCase):
    """The rows without a current entry after a change to the checkout, in a receipt that the
    module's text and the binary's seal wrote."""

    def setUp(self):
        self.checkout = GateCheckout(self)
        self.record(BOTH)

    def record(self, ids):
        receipt_binary.seal(self.checkout.receipt,
                            models.text_of(models.Checkout(self.checkout.root), ids))

    def stale(self):
        return models.stale(self.checkout.root)

    def test_a_receipt_it_writes_is_current(self):
        self.assertEqual(self.stale(), [])

    def test_a_missing_or_edited_receipt(self):
        self.checkout.replace("conformance/scheduled.receipt.md", "11 distinct", "10 distinct")
        self.assertEqual(self.stale(), BOTH)
        self.checkout.receipt.unlink()
        self.assertEqual(self.stale(), BOTH)

    def test_a_changed_row_and_a_row_of_the_other_tier(self):
        self.checkout.replace(TABLE, "\t34\t", "\t33\t")
        self.assertEqual(self.stale(), [])
        self.checkout.replace(TABLE, "\t11\t", "\t10\t")
        self.assertEqual(self.stale(), ["First"])

    def test_another_tla_rs(self):
        self.checkout.replace("Cargo.toml", "aaa111", "bbb222")
        self.assertEqual(self.stale(), BOTH)

    def test_a_row_without_an_entry(self):
        self.record(["Second"])
        self.assertEqual(self.stale(), ["First"])

    def test_a_file_that_is_gone(self):
        (self.checkout.root / "conformance/m/First.cfg").unlink()
        checkout = models.Checkout(self.checkout.root)
        self.assertEqual((list(checkout.entries), list(checkout.unread)), (["Second"], ["First"]))
        self.assertIn("First.cfg", checkout.unread["First"])
        self.assertEqual(self.stale(), ["First"])

    def test_a_checkout_without_the_list_of_refused_errors(self):
        (self.checkout.root / models.GATE).unlink()
        with self.assertRaises(ValueError):
            models.Checkout(self.checkout.root)


class Text(unittest.TestCase):
    """The text of the receipt."""

    def test_the_entry_of_a_violation_names_every_recorded_figure(self):
        row = dict(id="M", spec="M.tla", config="M.cfg", dir="d", verdict="invariant",
                   property="Safe", distinct="1234", generated="5678", depth="7", trace="6",
                   reference="TLC 2.19")
        self.assertIn("`M.tla` with `M.cfg` of `d`: invariant, Safe, 1,234 distinct states, 5,678 "
                      "generated, depth 7, a counterexample of 6 states. Recorded by TLC 2.19.",
                      models.entry(row, []))

    def test_the_checkout_gives_the_named_lines_of_each_part(self):
        checkout = GateCheckout(self)
        text = (checkout.root / TABLE).read_text(encoding="utf-8")
        line = next(line for line in text.split("\n") if line.startswith("First\t"))
        found = models.Checkout(checkout.root)
        self.assertEqual(found.top, [
            "- Version `tla-rs`: `aaa111`",
            f"- Refused errors `{models.GATE}`: "
            f"`{record_text.sha256_of(checkout.root / models.GATE)}`"])
        self.assertEqual(list(found.rows), BOTH)
        self.assertEqual(found.entries["First"][0], f"- Row `First`: `{record_text.sha256(line)}`")

    def test_the_committed_table_names_files_that_exist(self):
        record_text.use_the_binary()
        checkout = models.Checkout()
        self.assertEqual(checkout.unread, {})
        self.assertGreater(len(checkout.entries), 0)


if __name__ == "__main__":
    unittest.main()
