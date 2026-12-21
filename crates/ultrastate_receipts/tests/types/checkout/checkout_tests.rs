// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{Checkout, ReceiptError, SpecPaths};

use crate::utils_tests::{Scratch, ToyCheckout};

#[test]
fn a_checkout_holds_its_list_and_each_specification_below_its_root() {
    let checkout = ToyCheckout::new();
    let opened = checkout.open();
    assert_eq!(opened.root(), checkout.root());
    assert_eq!(opened.rows().len(), 5);
    let examples: Vec<_> = opened
        .examples()
        .iter()
        .map(|e| e.strip_prefix(checkout.root()).unwrap().to_owned())
        .collect();
    assert_eq!(
        examples,
        [
            std::path::Path::new("examples/plain"),
            std::path::Path::new("examples/toy")
        ]
    );
    assert_eq!(opened.proof_records().len(), 2);
}

#[test]
fn build_output_and_hidden_folders_hold_no_specification() {
    let checkout = ToyCheckout::new();
    for folder in ["target/x", ".git/x", "examples/toy/out/target"] {
        let _file = checkout.put(&format!("{folder}/{}", SpecPaths::FILE), "broken");
    }
    assert_eq!(checkout.open().examples().len(), 2);
    let _file = checkout.put(&format!("deeper/below/{}", SpecPaths::FILE), "spec = s\n");
    assert_eq!(checkout.open().examples().len(), 3);
}

#[test]
fn a_root_without_a_list_or_at_all_cannot_be_opened() {
    let scratch = Scratch::new();
    let missing = Checkout::open(&scratch.root().join("none")).unwrap_err();
    assert!(matches!(missing, ReceiptError::Io { .. }), "{missing}");
    let no_list = Checkout::open(scratch.root()).unwrap_err();
    assert!(
        no_list.to_string().contains("conformance/receipts.tsv"),
        "{no_list}"
    );
}
