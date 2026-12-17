# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/check-receipts.py on a small checkout in a temporary folder:

    python3 -m unittest discover -s scripts/tests -p 'check_receipts_tests.py'
"""
import json
import os
import pathlib
import shutil
import sys
import unittest
import unittest.mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from receipt_checkout import (  # noqa: E402
    ASSUMPTION, CONFIGURATIONS, EVERY, FAR, HEADER, OTHER, PLAIN, RECORD, SCHEDULED, SPEC, TOY,
    Checkout, receipts, scheduled_models)


class WhatAChangeMakesStale(Checkout):
    """A change of each kind, and the receipts and records that are then not current."""

    def stale_rows(self):
        return scheduled_models.compare(self.root)[2]

    def test_nothing_without_a_change(self):
        self.assertEqual(self.states(), dict.fromkeys(EVERY, "current"))

    def test_the_generator(self):
        self.append("crates/ultrastate_codegen/src/lib.rs")
        self.assert_not_current([])

    def test_the_code_of_a_check(self):
        self.append("crates/ultrastate_sweep/src/lib.rs")
        self.assert_not_current([])

    def test_a_check_crate(self):
        self.append("examples/toy/out/toy_check/src/lib.rs")
        self.assert_not_current([])

    def test_a_core(self):
        self.append("examples/toy/out/toy/src/lib.rs", "pub fn other() {}\n")
        self.assert_not_current([TOY])

    def test_a_file_more_in_a_core(self):
        self.put("examples/toy/out/toy/src/more.rs", "pub fn other() {}\n")
        self.assert_not_current([TOY])

    def test_the_header_of_a_core(self):
        self.replace("examples/toy/out/toy/src/lib.rs", HEADER.format(1), HEADER.format(2))
        self.assert_not_current([])

    def test_a_proof_module(self):
        self.append("examples/toy/proof/ToyProof.tla")
        self.assert_not_current([RECORD])

    def test_a_file_added_to_a_proof(self):
        self.put("examples/toy/proof/ToyLemmas.tla", "---- MODULE ToyLemmas ----\n====\n")
        self.assert_not_current([RECORD])

    def test_a_file_removed_from_a_proof(self):
        (self.root / "examples/toy/proof/ToyAssumptions.cfg").unlink()
        self.assert_not_current([RECORD])

    def test_a_module_the_proof_reaches(self):
        self.append(f"{SPEC}/lib/Lib.tla", "Other == 1\n")
        self.assert_not_current([TOY, OTHER, FAR, RECORD, SCHEDULED])
        self.assertEqual(self.stale_rows(), ["MCToy", "MCOther"])

    def test_a_comment_of_a_module(self):
        self.replace(f"{SPEC}/Toy.tla", "a comment", "a better comment")
        self.assert_not_current([TOY, OTHER, FAR, RECORD, SCHEDULED])

    def test_a_module_the_proof_does_not_reach(self):
        self.append(f"{SPEC}/config/MCOther.tla")
        self.assert_not_current([OTHER, SCHEDULED])
        self.assertEqual(self.stale_rows(), ["MCOther"])

    def test_a_module_found_before_the_one_that_was_read(self):
        self.put(f"{SPEC}/config/Lib.tla", "---- MODULE Lib ----\nOther == 1\n====\n")
        self.assertEqual(self.states()[TOY], "stale")

    def test_a_configuration(self):
        self.append(f"{SPEC}/config/MCToy.cfg")
        self.assert_not_current([TOY, SCHEDULED])
        self.assertEqual(self.stale_rows(), ["MCToy"])

    def test_a_row_of_the_gate(self):
        self.replace("conformance/expected.tsv", "MCToy.cfg\t-\tpass\t-\t9",
                     "MCToy.cfg\t-\tpass\t-\t8")
        self.assert_not_current([SCHEDULED])
        self.assertEqual(self.stale_rows(), ["MCToy"])

    def test_the_version_of_tla_rs(self):
        self.replace("Cargo.toml", "aaaa", "dddd")
        self.assert_not_current(EVERY)
        self.assertEqual(self.stale_rows(), ["MCToy", "MCOther"])

    def test_the_version_of_tlapm(self):
        self.replace("scripts/proof-gate.py", "bbbb", "dddd")
        self.assert_not_current([RECORD])

    def test_the_errors_the_checks_refuse(self):
        self.append(receipts.CHECKS, "crate\tcheck\tanother\n")
        self.assert_not_current(CONFIGURATIONS)

    def test_the_errors_the_proof_gate_refuses(self):
        self.append(receipts.PROOFS, "another\terror\n")
        self.assert_not_current([RECORD])

    def test_the_errors_the_conformance_gate_refuses(self):
        self.append(receipts.GATE, "another\terror\n")
        self.assert_not_current([SCHEDULED])
        self.assertEqual(self.stale_rows(), ["MCToy", "MCOther"])


class WhatFailsAPush(Checkout):
    """The exit status in each state, and what a nightly run then runs."""

    def assert_push(self, status, name, state):
        """The script exits with `status` and prints the receipt or record `name` in this `state`;
        the targets of a nightly run hold it exactly when it is to be written again."""
        code, out, _ = self.run_script()
        self.assertEqual(code, status, out)
        self.assertIn(f"{state:9}  {name}\n", out)
        stale = json.loads(self.run_script("--targets", "stale")[1])
        stale += json.loads(self.run_script("--targets", "proofs")[1])
        self.assertEqual([entry["file"] for entry in stale],
                         [] if state in ("current", "unchecked") else [name])
        return out

    def test_current_passes(self):
        for name in EVERY:
            self.assert_push(0, name, "current")

    def test_edited_by_hand_fails(self):
        for name in EVERY:
            with self.subTest(name):
                self.edit(name)
                out = self.assert_push(1, name, "edited")
                self.assertIn(f"  {name} is edited: make ", out)
                self.write_all()

    def test_a_receipt_without_its_own_hash_is_edited(self):
        text = self.read(OTHER)
        self.put(OTHER, text[:text.rindex("Content: ")])
        self.assert_push(1, OTHER, "edited")

    def test_an_edit_is_found_before_any_other_difference(self):
        self.edit(TOY)
        self.append(f"{SPEC}/config/MCToy.cfg")
        self.write_scheduled("MCToy", "MCOther")
        self.assertNotIn("differs", self.assert_push(1, TOY, "edited"))

    def test_the_stale_receipt_of_a_committed_crate_fails(self):
        self.append("examples/toy/out/toy/src/lib.rs", "pub fn other() {}\n")
        out = self.assert_push(1, TOY, "stale")
        self.assertIn("Core `toy` differs", out)
        self.assertIn("write it again: make receipt-toy", out)
        self.assertNotIn("first generate", out)

    def test_a_changed_specification_asks_for_the_crate_first(self):
        self.append("examples/plain/spec/Plain.tla")
        self.assertIn("first generate its crate again", self.assert_push(1, PLAIN, "stale"))

    def test_the_missing_receipt_of_a_committed_crate_fails(self):
        (self.root / PLAIN).unlink()
        self.assertIn("write it: make receipt-plain", self.assert_push(1, PLAIN, "missing"))

    def test_a_stale_record_of_a_proof_fails(self):
        self.append("examples/toy/proof/ToyProof.tla")
        out = self.assert_push(1, RECORD, "stale")
        self.assertIn("make check-proofs", out)
        self.assertIn("not proved: the proof's record is stale", out)

    def test_a_stale_receipt_without_a_committed_crate_is_reported(self):
        self.seal(OTHER, "a" * 4, "d" * 4)
        out = self.assert_push(0, OTHER, "stale")
        self.assertIn("its core is not committed", out)

    def test_a_stale_exploration_is_reported(self):
        self.append(f"{SPEC}/config/MCFar.cfg")
        self.assertIn("write it again: make check-far", self.assert_push(0, FAR, "stale"))

    def test_a_stale_row_of_the_gate_is_reported(self):
        self.write_scheduled("MCToy")
        self.assertIn("MCOther: no entry", self.assert_push(0, SCHEDULED, "stale"))

    def test_a_missing_receipt_without_a_committed_crate_is_reported(self):
        for name in (OTHER, FAR, SCHEDULED):
            with self.subTest(name):
                (self.root / name).unlink()
                self.assert_push(0, name, "missing")
                self.write_all()

    def test_a_proof_without_a_record_is_reported(self):
        (self.root / RECORD).unlink()
        out = self.assert_push(0, RECORD, "unchecked")
        self.assertIn("proof not checked", out)
        self.assertNotIn("proved, if", out)

    def test_a_checkout_without_git(self):
        with unittest.mock.patch.dict(os.environ, {"PATH": ""}):
            self.assertEqual(self.run_script()[0], 0)


class WhatAReceiptNames(Checkout):
    """A receipt names everything its claims depend on, and nothing else."""

    def test_a_missing_line_of_each_kind(self):
        for name, key in ((TOY, "Configuration `MCToy.cfg`"), (TOY, "Module `Lib.tla`"),
                          (TOY, "Core `toy`"), (OTHER, "Core `toy_other`"),
                          (TOY, "Version `tla-rs`"), (TOY, f"Refused errors `{receipts.CHECKS}`")):
            with self.subTest(key):
                line = next(line for line in self.read(name).splitlines() if key in line)
                self.seal(name, f"{line}\n", "")
                self.assert_not_current([name])
                self.write_all()

    def test_the_core_of_another_crate(self):
        self.seal(TOY, "Core `toy`", "Core `plain`")
        _, out, _ = self.run_script()
        self.assertIn("it names no Core `toy`", out)
        self.assertIn("it names Core `plain`, on which the crate does not rest", out)

    def test_a_configuration_that_is_gone(self):
        (self.root / f"{SPEC}/config/MCFar.cfg").unlink()
        self.assertIn("Configuration `MCFar.cfg` is not in the checkout", self.run_script()[1])

    def test_a_module_that_is_gone(self):
        (self.root / f"{SPEC}/lib/Lib.tla").unlink()
        self.assertIn("no module Lib in ", self.run_script()[1])


class WhatAProofCovers(Checkout):
    """The report on the proof beside the receipt of a crate."""

    def lines_below(self, name):
        _, out, _ = self.run_script()
        lines = out.split(f"  {name}\n")[1].splitlines()
        end = next(i for i, line in enumerate(lines) if not line.startswith(" "))
        return "\n".join(lines[:end])

    def test_proved_with_the_constants_beside_the_assumptions(self):
        for name in (TOY, OTHER):
            found = self.lines_below(name)
            self.assertIn("proved, if", found)
            self.assertIn("constants:   N = 3, Buggy = FALSE", found)
            self.assertIn(f"assumption:  {ASSUMPTION}", found)
            self.assertNotIn("# The assumptions.", found)

    def test_an_exploration_is_not_called_proved(self):
        self.assertNotIn("proved", self.lines_below(FAR))

    def test_an_example_without_a_proof(self):
        self.assertIn("no proof", self.lines_below(PLAIN))
        self.assertIn("no proof   examples/plain\n", self.run_script()[1])

    def test_not_with_a_stale_receipt(self):
        self.append(f"{SPEC}/config/MCToy.cfg")
        self.assertIn("not proved: the receipt is stale", self.lines_below(TOY))

    def test_not_over_another_module(self):
        # The model takes `Toy` from the folder `config`, the proof from `spec`.
        self.put(f"{SPEC}/config/Toy.tla", "---- MODULE Toy ----\nEXTENDS Lib\n====\n")
        self.write_all()
        self.assert_not_current([])
        self.assertIn("not proved: the proof rests on another Toy.tla", self.lines_below(TOY))

    def test_not_without_a_shared_module(self):
        self.put(f"{SPEC}/config/MCToy.tla", "---- MODULE MCToy ----\n====\n")
        self.write_all()
        self.assertIn("name no module in common", self.lines_below(TOY))

    def test_not_without_constants(self):
        self.seal(TOY, "- Bounds: N = 3, Buggy = FALSE\n", "")
        self.assertIn("names no constants", self.lines_below(TOY))


class TheList(Checkout):
    """conformance/receipts.tsv, held to the makefile and the examples."""

    LIST = "conformance/receipts.tsv"

    def assert_refused(self, sentence):
        status, out, errors = self.run_script()
        self.assertNotEqual(status, 0)
        self.assertIn(sentence, f"{status}{out}{errors}")

    def test_files_that_it_does_not_name(self):
        for name in ("examples/toy/out/more.receipt.md", "examples/toy/out/more.exploration.md",
                     "examples/plain/more/proof.receipt.md"):
            with self.subTest(name):
                self.put(name, self.read(TOY))
                self.assert_refused(f"{name} is not in {self.LIST}")
                (self.root / name).unlink()

    def test_a_committed_crate_that_it_does_not_name(self):
        self.put("examples/toy/out/new/Cargo.toml", "[package]\n")
        self.assert_refused("the crate examples/toy/out/new has no receipt")

    def test_a_committed_crate_marked_as_reported(self):
        self.replace(self.LIST, "verify-receipt-toy\tfails", "verify-receipt-toy\treports")
        self.assert_refused("but its crate is committed")

    def test_a_crate_that_is_gone(self):
        shutil.rmtree(self.root / "examples/toy/out/toy")
        self.assert_refused("but its crate is not committed")

    def test_malformed_lines(self):
        for old, new, sentence in (
                ("receipt-plain\tv", "receipt-plan\tv", "has no target `receipt-plan`"),
                ("verify-receipt-plain", "verify-plain", "has no target `verify-plain`"),
                ("check-far", "-", "has no target `-`"),
                ("\tfails", "\tmaybe", "is not a file, two make targets and"),
                ("check-far\t-\t", "check-far\t", "is not a file, two make targets and"),
                (OTHER, TOY, "toy.receipt is listed twice"),
                (OTHER, "examples/toy/README.md", "examples/toy/README.md is no receipt"),
                ("file\twrite", "write\tfile", "does not name the columns")):
            with self.subTest(sentence):
                before = self.read(self.LIST)
                self.replace(self.LIST, old, new)
                self.assert_refused(sentence)
                self.assertNotEqual(self.run_script("--targets", "stale")[0], 0)
                self.put(self.LIST, before)


if __name__ == "__main__":
    unittest.main()
