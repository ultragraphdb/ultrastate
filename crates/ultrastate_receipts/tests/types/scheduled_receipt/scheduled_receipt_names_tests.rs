// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::ScheduledReceipt;

use crate::utils_tests::toy_checkout::SCHEDULED;
use crate::utils_tests::ToyCheckout;

/// The named lines and headings of the receipt the Python wrote, one a line.
fn named_by_the_receipt(checkout: &ToyCheckout) -> String {
    checkout
        .read(SCHEDULED)
        .lines()
        .filter(|line| line.starts_with("- ") || line.starts_with("## "))
        .map(|line| format!("{line}\n"))
        .collect()
}

fn names(checkout: &ToyCheckout) -> Result<String, String> {
    ScheduledReceipt::new(checkout.root())
        .names()
        .map_err(|error| error.to_string())
}

#[test]
fn the_names_of_a_current_receipt_are_its_own() {
    let checkout = ToyCheckout::new();
    assert_eq!(names(&checkout), Ok(named_by_the_receipt(&checkout)));
}

#[test]
fn a_row_whose_files_cannot_be_read_says_why() {
    let checkout = ToyCheckout::new();
    checkout.remove("examples/toy/spec/config/MCOther.cfg");
    let found = names(&checkout).unwrap();
    let (_, other) = found.split_once("## MCOther\n").unwrap();
    assert!(
        other.starts_with("! ") && other.contains("MCOther.cfg"),
        "{other}"
    );
    assert_eq!(other.lines().count(), 1, "{other}");
}

#[test]
fn a_checkout_without_the_pin_or_the_list_names_nothing() {
    let unpinned = ToyCheckout::new();
    let _file = unpinned.put("Cargo.toml", "[workspace]\n");
    assert!(names(&unpinned).unwrap_err().contains("tla-rs"));
    let unlisted = ToyCheckout::new();
    unlisted.remove(ScheduledReceipt::GATE);
    assert_eq!(
        names(&unlisted),
        Err(format!(
            "the checkout has no Refused errors `{}`",
            ScheduledReceipt::GATE
        ))
    );
}
