// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::Targets;

use crate::utils_tests::toy_checkout::{FAR, OTHER, PLAIN, RECORD, SCHEDULED, SPEC, TOY};
use crate::utils_tests::{python_fixture, ToyCheckout};

/// The matrix `which` of the checkout, by file, with each entry's target.
fn targets(checkout: &ToyCheckout, which: Targets) -> Vec<(String, String)> {
    let json = checkout.open().targets(which).unwrap();
    json.split("{\"name\": ")
        .skip(1)
        .map(|entry| {
            let field = |key: &str| {
                entry
                    .split(&format!("\"{key}\": \""))
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap()
                    .to_owned()
            };
            (field("file"), field("target"))
        })
        .collect()
}

#[test]
fn the_matrices_are_the_pythons() {
    let checkout = ToyCheckout::new();
    for (which, name) in [
        (Targets::Stale, "stale"),
        (Targets::All, "all"),
        (Targets::Proofs, "proofs"),
    ] {
        let json = format!("{}\n", checkout.open().targets(which).unwrap());
        assert_eq!(json, python_fixture(&format!("targets-{name}.json")));
    }
    checkout.append("examples/toy/out/toy/src/lib.rs", "pub fn other() {}\n");
    checkout.edit(PLAIN);
    checkout.append(&format!("{SPEC}/config/MCFar.cfg"), "\\* another comment\n");
    checkout.keep_entries(&["MCToy"]);
    checkout.append("examples/toy/proof/ToyProof.tla", "\\* another comment\n");
    for (which, name) in [
        (Targets::Stale, "stale"),
        (Targets::All, "all"),
        (Targets::Proofs, "proofs"),
    ] {
        let json = format!("{}\n", checkout.open().targets(which).unwrap());
        assert_eq!(
            json,
            python_fixture(&format!("targets-failing-{name}.json"))
        );
    }
}

#[test]
fn nothing_is_stale() {
    let checkout = ToyCheckout::new();
    assert_eq!(checkout.open().targets(Targets::Stale).unwrap(), "[]");
    assert_eq!(checkout.open().targets(Targets::Proofs).unwrap(), "[]");
}

#[test]
fn every_receipt_that_is_not_current_by_its_writing_target() {
    let checkout = ToyCheckout::new();
    checkout.append(&format!("{SPEC}/lib/Lib.tla"), "\\* more\n");
    checkout.edit(PLAIN);
    checkout.remove(FAR);
    let wanted = [
        (TOY, "receipt-toy"),
        (OTHER, "receipt-other"),
        (FAR, "check-far"),
        (PLAIN, "receipt-plain"),
        (SCHEDULED, "conformance"),
    ];
    let wanted: Vec<(String, String)> = wanted
        .iter()
        .map(|(f, t)| ((*f).to_owned(), (*t).to_owned()))
        .collect();
    assert_eq!(targets(&checkout, Targets::Stale), wanted);
    assert_eq!(
        targets(&checkout, Targets::Proofs),
        [(RECORD.to_owned(), "check-proofs".to_owned())]
    );
}

#[test]
fn every_receipt_by_its_verifying_target_where_it_is_current() {
    let checkout = ToyCheckout::new();
    checkout.edit(PLAIN);
    let wanted = [
        (TOY, "verify-receipt-toy"),
        (OTHER, "verify-receipt-other"),
        (FAR, "check-far"),
        (PLAIN, "receipt-plain"),
        (SCHEDULED, "conformance-all"),
    ];
    let wanted: Vec<(String, String)> = wanted
        .iter()
        .map(|(f, t)| ((*f).to_owned(), (*t).to_owned()))
        .collect();
    assert_eq!(targets(&checkout, Targets::All), wanted);
}

#[test]
fn the_name_of_an_entry_holds_no_slash() {
    let checkout = ToyCheckout::new();
    checkout.edit(PLAIN);
    checkout.edit(RECORD);
    assert!(checkout
        .open()
        .targets(Targets::Stale)
        .unwrap()
        .starts_with("[{\"name\": \"plain.receipt\""));
    assert!(checkout
        .open()
        .targets(Targets::Proofs)
        .unwrap()
        .starts_with("[{\"name\": \"toy\""));
}

#[test]
fn a_choice_by_its_name() {
    assert_eq!(Targets::parse("stale").unwrap(), Targets::Stale);
    assert_eq!(Targets::parse("all").unwrap(), Targets::All);
    assert_eq!(Targets::parse("proofs").unwrap(), Targets::Proofs);
    assert_eq!(Targets::parse("rocq").unwrap(), Targets::Rocq);
    assert_eq!(Targets::parse("cores").unwrap(), Targets::Cores);
    assert_eq!(Targets::parse("clusters").unwrap(), Targets::Clusters);
    let error = Targets::parse("some").unwrap_err().to_string();
    assert_eq!(
        error,
        "--targets takes stale, all, proofs, rocq, cores or clusters, not `some`"
    );
}
