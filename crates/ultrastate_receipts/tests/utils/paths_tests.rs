// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::Checkout;

use crate::utils_tests::ToyCheckout;

#[test]
fn records_below_build_output_or_hidden_folders_are_not_the_checkouts() {
    let checkout = ToyCheckout::new();
    let receipt = checkout.read("examples/toy/out/toy.receipt.md");
    for path in [
        "target/a.receipt.md",
        ".cache/b.exploration.md",
        "examples/toy/out/toy/target/c.receipt.md",
    ] {
        let _file = checkout.put(path, &receipt);
    }
    assert!(checkout.open().list_problems().unwrap().is_empty());
}

#[test]
fn a_root_given_with_dots_is_the_same_checkout() {
    let checkout = ToyCheckout::new();
    let dotted = checkout.root().join("examples/./../.");
    assert_eq!(Checkout::open(&dotted).unwrap().root(), checkout.root());
}

#[test]
fn a_broken_link_or_a_linked_folder_holds_no_record() {
    let checkout = ToyCheckout::new();
    std::os::unix::fs::symlink(
        checkout.root().join("gone.receipt.md"),
        checkout.root().join("examples/broken.receipt.md"),
    )
    .unwrap();
    std::os::unix::fs::symlink(
        checkout.root().join("examples/toy"),
        checkout.root().join("linked"),
    )
    .unwrap();
    assert!(checkout.open().list_problems().unwrap().is_empty());
}
