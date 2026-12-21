// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::ScheduledReceipt;

use crate::utils_tests::toy_checkout::{EVERY, FAR, OTHER, PLAIN, RECORD, SCHEDULED, SPEC, TOY};
use crate::utils_tests::{python_fixture, ToyCheckout};

fn stale_rows(checkout: &ToyCheckout) -> Vec<String> {
    ScheduledReceipt::new(checkout.root())
        .compare()
        .unwrap()
        .stale_rows()
        .to_vec()
}

#[test]
fn the_report_of_a_current_checkout_is_the_pythons() {
    let checkout = ToyCheckout::new();
    let report = checkout.open().report().unwrap();
    assert_eq!(report.text(), python_fixture("check.txt"));
    assert!(report.failures().is_empty());
}

#[test]
fn nothing_without_a_change() {
    let checkout = ToyCheckout::new();
    checkout.assert_not_current(&[], "stale");
    assert_eq!(checkout.states().len(), EVERY.len());
}

#[test]
fn files_no_receipt_rests_on() {
    let checkout = ToyCheckout::new();
    checkout.append("crates/ultrastate_codegen/src/lib.rs", "// more\n");
    checkout.append("crates/ultrastate_sweep/src/lib.rs", "// more\n");
    checkout.append("examples/toy/out/toy_check/src/lib.rs", "// more\n");
    checkout.replace("examples/toy/out/toy/src/lib.rs", "sha256 1", "sha256 2");
    checkout.assert_not_current(&[], "stale");
}

#[test]
fn a_core_and_a_file_more_in_it() {
    {
        let checkout = ToyCheckout::new();
        checkout.append("examples/toy/out/toy/src/lib.rs", "pub fn other() {}\n");
        checkout.assert_not_current(&[TOY], "stale");
    }
    {
        let checkout = ToyCheckout::new();
        let _file = checkout.put("examples/toy/out/toy/src/more.rs", "pub fn other() {}\n");
        checkout.assert_not_current(&[TOY], "stale");
    }
}

#[test]
fn the_files_of_a_proof() {
    {
        let checkout = ToyCheckout::new();
        checkout.append("examples/toy/proof/ToyProof.tla", "\\* more\n");
        checkout.assert_not_current(&[RECORD], "stale");
    }
    {
        let checkout = ToyCheckout::new();
        let _file = checkout.put(
            "examples/toy/proof/ToyLemmas.tla",
            "---- MODULE ToyLemmas ----\n====\n",
        );
        checkout.assert_not_current(&[RECORD], "stale");
    }
    {
        let checkout = ToyCheckout::new();
        checkout.remove("examples/toy/proof/ToyAssumptions.cfg");
        checkout.assert_not_current(&[RECORD], "stale");
    }
}

#[test]
fn a_module_every_model_and_the_proof_reach() {
    {
        let checkout = ToyCheckout::new();
        checkout.append(&format!("{SPEC}/lib/Lib.tla"), "Other == 1\n");
        checkout.assert_not_current(&[TOY, OTHER, FAR, RECORD, SCHEDULED], "stale");
        assert_eq!(stale_rows(&checkout), ["MCToy", "MCOther"]);
    }
    {
        let checkout = ToyCheckout::new();
        checkout.replace(&format!("{SPEC}/Toy.tla"), "a comment", "a better comment");
        checkout.assert_not_current(&[TOY, OTHER, FAR, RECORD, SCHEDULED], "stale");
    }
}

#[test]
fn a_module_the_proof_does_not_reach() {
    let checkout = ToyCheckout::new();
    checkout.append(&format!("{SPEC}/config/MCOther.tla"), "\\* more\n");
    checkout.assert_not_current(&[OTHER, SCHEDULED], "stale");
    assert_eq!(stale_rows(&checkout), ["MCOther"]);
}

#[test]
fn a_module_found_before_the_one_that_was_read() {
    let checkout = ToyCheckout::new();
    let _file = checkout.put(
        &format!("{SPEC}/config/Lib.tla"),
        "---- MODULE Lib ----\nOther == 1\n====\n",
    );
    let states = checkout.states();
    assert!(
        states.contains(&(TOY.to_owned(), "stale".to_owned())),
        "{states:?}"
    );
}

#[test]
fn a_configuration_and_a_row() {
    {
        let checkout = ToyCheckout::new();
        checkout.append(&format!("{SPEC}/config/MCToy.cfg"), "\n");
        checkout.assert_not_current(&[TOY, SCHEDULED], "stale");
        assert_eq!(stale_rows(&checkout), ["MCToy"]);
    }
    {
        let checkout = ToyCheckout::new();
        checkout.replace(
            "conformance/expected.tsv",
            "MCToy.cfg\t-\tpass\t-\t9",
            "MCToy.cfg\t-\tpass\t-\t8",
        );
        checkout.assert_not_current(&[SCHEDULED], "stale");
        assert_eq!(stale_rows(&checkout), ["MCToy"]);
    }
}

#[test]
fn the_versions_and_the_lists_of_refused_errors() {
    {
        let checkout = ToyCheckout::new();
        checkout.replace("Cargo.toml", "aaaa", "dddd");
        checkout.assert_not_current(&EVERY, "stale");
        assert_eq!(stale_rows(&checkout), ["MCToy", "MCOther"]);
    }
    {
        let checkout = ToyCheckout::new();
        checkout.replace("scripts/proof-gate.py", "bbbb", "dddd");
        checkout.assert_not_current(&[RECORD], "stale");
    }
    {
        let checkout = ToyCheckout::new();
        checkout.append("conformance/refused/checks.txt", "crate\tcheck\tanother\n");
        checkout.assert_not_current(&[TOY, OTHER, FAR, PLAIN], "stale");
    }
    {
        let checkout = ToyCheckout::new();
        checkout.append("conformance/refused/proofs.txt", "another\terror\n");
        checkout.assert_not_current(&[RECORD], "stale");
    }
    {
        let checkout = ToyCheckout::new();
        checkout.append("conformance/refused/gate.txt", "another\terror\n");
        checkout.assert_not_current(&[SCHEDULED], "stale");
        assert_eq!(stale_rows(&checkout), ["MCToy", "MCOther"]);
    }
}

#[test]
fn a_root_that_states_its_pins_in_their_file() {
    let checkout = ToyCheckout::new();
    let before = checkout.states();
    let _pins = checkout.put("conformance/pins", "tla-rs = aaaa\ntlapm = bbbb\n");
    checkout.replace("scripts/proof-gate.py", "bbbb", "dddd");
    checkout.replace("Cargo.toml", "aaaa", "dddd");
    assert_eq!(checkout.states(), before);
    checkout.replace("conformance/pins", "bbbb", "eeee");
    checkout.assert_not_current(&[RECORD], "stale");
}

#[test]
fn a_stale_row_of_the_gate() {
    let checkout = ToyCheckout::new();
    checkout.keep_entries(&["MCToy"]);
    checkout.assert_not_current(&[SCHEDULED], "stale");
    let report = checkout.open().report().unwrap();
    assert!(report.text().contains("MCOther: no entry"));
    assert!(report.failures().is_empty());
}
