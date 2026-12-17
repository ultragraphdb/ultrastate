# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of the modes `--targets` and `--adopt` of scripts/check-receipts.py on a small checkout in
a temporary folder:

    python3 -m unittest discover -s scripts/tests -p 'check_receipts_targets_tests.py'
"""
import json
import pathlib
import shutil
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from receipt_checkout import (  # noqa: E402
    EVERY, FAR, OTHER, PLAIN, RECORD, SCHEDULED, SPEC, TOY, Checkout, scheduled_models)

TARGETS = {TOY: "receipt-toy", OTHER: "receipt-other", FAR: "check-far", PLAIN: "receipt-plain",
           SCHEDULED: "conformance"}


class Targets(Checkout):
    """The matrix of a workflow."""

    def targets(self, which):
        status, out, _ = self.run_script("--targets", which)
        self.assertEqual((status, out.count("\n")), (0, 1))
        return {entry["file"]: entry["target"] for entry in json.loads(out)}

    def test_nothing_is_stale(self):
        self.assertEqual(self.run_script("--targets", "stale")[1], "[]\n")
        self.assertEqual(self.run_script("--targets", "proofs")[1], "[]\n")

    def test_every_receipt_that_is_not_current_by_its_writing_target(self):
        self.append(f"{SPEC}/lib/Lib.tla")
        self.edit(PLAIN)
        (self.root / FAR).unlink()
        self.assertEqual(self.targets("stale"), TARGETS)
        self.assertEqual(self.targets("proofs"), {RECORD: "check-proofs"})

    def test_every_receipt_by_its_verifying_target_where_it_is_current(self):
        self.edit(PLAIN)
        self.assertEqual(self.targets("all"), {
            TOY: "verify-receipt-toy", OTHER: "verify-receipt-other", FAR: "check-far",
            PLAIN: "receipt-plain", SCHEDULED: "conformance-all"})

    def test_the_name_of_an_entry_holds_no_slash(self):
        self.edit(PLAIN)
        self.edit(RECORD)
        self.assertEqual(json.loads(self.run_script("--targets", "stale")[1])[0]["name"],
                         "plain.receipt")
        self.assertEqual(json.loads(self.run_script("--targets", "proofs")[1])[0]["name"], "toy")


class Adoption(Checkout):
    """Receipts that an earlier run kept in a folder."""

    def keep(self, *names):
        for name in names:
            (self.kept / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(self.root / name, self.kept / name)

    def adopt(self):
        status, out, errors = self.run_script("--adopt", self.kept, "--targets", "stale")
        self.assertEqual(status, 0)
        self.assertEqual(len(json.loads(out)), sum(1 for name, state in self.states().items()
                                                   if state != "current" and name != RECORD))
        return errors

    def test_a_missing_folder(self):
        self.assertEqual(self.adopt(), "")

    def test_a_current_one_over_one_that_is_not(self):
        self.keep(*EVERY)
        self.edit(TOY)
        (self.root / OTHER).unlink()
        self.seal(FAR, "Core `toy_far`", "Core `toy`")
        self.seal(RECORD, "bbbb", "dddd")
        (self.root / SCHEDULED).unlink()
        errors = self.adopt()
        self.assert_not_current([])
        self.assertEqual(sorted(errors.splitlines()), sorted(
            f"adopted {name}, current" for name in EVERY - {PLAIN}))

    def test_the_first_record_of_a_proof(self):
        self.keep(RECORD)
        (self.root / RECORD).unlink()
        self.adopt()
        self.assert_not_current([])

    def test_not_over_a_current_one(self):
        self.keep(TOY)
        self.seal(TOY, "Threads: 1", "Threads: 2")
        self.adopt()
        self.assertIn("Threads: 2", self.read(TOY))

    def test_not_one_that_is_stale_or_edited(self):
        self.edit(OTHER)
        self.keep(TOY, OTHER, RECORD)
        self.write_crate(OTHER)
        self.append(f"{SPEC}/Toy.tla")
        self.seal(TOY, "Threads: 1", "Threads: 2")
        (self.root / OTHER).unlink()
        self.seal(RECORD, "| 2 |", "| 3 |")
        ours = self.read(TOY), self.read(RECORD)
        self.assertEqual(self.adopt(), "")
        self.assertEqual((self.read(TOY), self.read(RECORD)), ours)
        self.assertFalse((self.root / OTHER).exists())

    def test_a_receipt_of_the_gate_with_fewer_stale_rows(self):
        self.write_scheduled("MCToy")
        self.keep(SCHEDULED)
        self.write_scheduled()
        self.assertEqual(self.adopt(), f"adopted {SCHEDULED}, stale\n")
        self.assertEqual(scheduled_models.compare(self.root)[2], ["MCOther"])

    def test_not_a_receipt_of_the_gate_with_as_many_stale_rows_or_an_edited_one(self):
        self.write_scheduled("MCToy")
        self.keep(SCHEDULED)
        self.write_scheduled("MCOther")
        self.assertEqual(self.adopt(), "")
        (self.kept / SCHEDULED).write_text("# edited\n", encoding="utf-8")
        self.assertEqual(self.adopt(), "")
        self.assertEqual(scheduled_models.compare(self.root)[2], ["MCToy"])

    def test_a_file_the_list_does_not_name(self):
        self.keep(TOY)
        (self.kept / TOY).rename(self.kept / TOY.replace("toy.receipt", "more.receipt"))
        self.adopt()
        self.assertEqual(self.run_script()[0], 0)


if __name__ == "__main__":
    unittest.main()
