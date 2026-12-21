// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{Checkout, ReceiptList};

use crate::utils_tests::toy_checkout::{OTHER, TOY};
use crate::utils_tests::ToyCheckout;

/// The failures of the report, or the error that stops the comparison, as one text.
fn refusal(checkout: &ToyCheckout) -> String {
    match Checkout::open(checkout.root()).and_then(|opened| opened.report()) {
        Ok(report) => report.failures().join("\n"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn files_that_it_does_not_name() {
    for name in [
        "examples/toy/out/more.receipt.md",
        "examples/toy/out/more.exploration.md",
        "examples/plain/more/proof.receipt.md",
    ] {
        let checkout = ToyCheckout::new();
        let _file = checkout.put(name, &checkout.read(TOY));
        assert!(refusal(&checkout).contains(&format!("{name} is not in {}", ReceiptList::FILE)));
    }
}

#[test]
fn committed_crates_it_leaves_out_or_marks_wrongly() {
    {
        let checkout = ToyCheckout::new();
        let _file = checkout.put("examples/toy/out/new/Cargo.toml", "[package]\n");
        let _check = checkout.put("examples/toy/out/new_check/Cargo.toml", "[package]\n");
        let found = refusal(&checkout);
        assert!(
            found.contains("the crate examples/toy/out/new has no receipt"),
            "{found}"
        );
        assert!(!found.contains("new_check"), "{found}");
    }
    {
        let checkout = ToyCheckout::new();
        checkout.replace(
            ReceiptList::FILE,
            "verify-receipt-toy\tfails",
            "verify-receipt-toy\treports",
        );
        assert!(refusal(&checkout).contains(
            "marks examples/toy/out/toy.receipt.md `reports`, but its crate is committed"
        ));
    }
    {
        let checkout = ToyCheckout::new();
        std::fs::remove_dir_all(checkout.root().join("examples/toy/out/toy")).unwrap();
        assert!(refusal(&checkout).contains("`fails`, but its crate is not committed"));
    }
}

#[test]
fn an_example_whose_paths_cannot_be_read() {
    let checkout = ToyCheckout::new();
    let _file = checkout.put("examples/plain/config.path", "spec\n");
    assert!(refusal(&checkout).contains("is not `<name> = <path>`"));
}

#[test]
fn malformed_lines() {
    let cases = [
        (
            "receipt-plain\tv",
            "receipt-plan\tv",
            "has no target `receipt-plan`",
        ),
        (
            "verify-receipt-plain",
            "verify-plain",
            "has no target `verify-plain`",
        ),
        ("check-far", "-", "has no target `-`"),
        ("\tfails", "\tmaybe", "is not a file, two make targets and"),
        (
            "check-far\t-\t",
            "check-far\t",
            "is not a file, two make targets and",
        ),
        (OTHER, TOY, "toy.receipt is listed twice"),
        (
            OTHER,
            "examples/toy/README.md",
            "examples/toy/README.md is no receipt",
        ),
        ("file\twrite", "write\tfile", "does not name the columns"),
    ];
    for (old, new, sentence) in cases {
        let checkout = ToyCheckout::new();
        checkout.replace(ReceiptList::FILE, old, new);
        let error = ReceiptList::read(checkout.root()).unwrap_err().to_string();
        assert!(error.contains(sentence), "{error}");
        assert!(error.starts_with(ReceiptList::FILE), "{error}");
    }
}

#[test]
fn an_empty_list_and_a_root_without_a_makefile() {
    {
        let checkout = ToyCheckout::new();
        let _file = checkout.put(ReceiptList::FILE, "");
        assert!(ReceiptList::read(checkout.root())
            .unwrap_err()
            .to_string()
            .contains("does not name the columns"));
    }
    {
        let checkout = ToyCheckout::new();
        checkout.remove("makefile");
        assert!(ReceiptList::read(checkout.root())
            .unwrap_err()
            .to_string()
            .contains("makefile"));
    }
}

#[test]
fn the_rows_in_the_lists_order() {
    let checkout = ToyCheckout::new();
    let list = ReceiptList::read(checkout.root()).unwrap();
    let names: Vec<&str> = list.rows().iter().map(|row| row.name()).collect();
    assert_eq!(
        names,
        [
            "toy.receipt",
            "toy_other.receipt",
            "toy_far.exploration",
            "plain.receipt",
            "scheduled.receipt"
        ]
    );
}

#[test]
fn a_target_is_a_word_that_a_colon_follows() {
    let checkout = ToyCheckout::new();
    checkout.append("makefile", "verify-plain = 1\n:\n\tnothing\n");
    for (old, new, sentence) in [
        (
            "verify-receipt-plain",
            "verify-plain",
            "has no target `verify-plain`",
        ),
        ("\treceipt-plain\t", "\t\t", "has no target ``"),
    ] {
        checkout.replace(ReceiptList::FILE, old, new);
        let error = ReceiptList::read(checkout.root()).unwrap_err().to_string();
        assert!(error.contains(sentence), "{error}");
        checkout.replace(ReceiptList::FILE, new, old);
    }
}
