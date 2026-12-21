// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{Command, ReceiptError, CHECKS};

use crate::utils_tests::toy_checkout::{SPEC, TOY};
use crate::utils_tests::ToyCheckout;

/// What `names model` printed for `args`, or its error.
fn names(checkout: &ToyCheckout, args: &str) -> Result<String, ReceiptError> {
    let mut all = vec!["--root".to_owned(), checkout.root().display().to_string()];
    all.extend(format!("names model {args}").split(' ').map(str::to_owned));
    let command = Command::parse(&all, checkout.root()).unwrap();
    let mut out = Vec::new();
    let status = command.run(&mut "".as_bytes(), &mut out, &mut Vec::new())?;
    assert_eq!(status, 0);
    Ok(String::from_utf8(out).unwrap())
}

/// The named lines of the toy's receipt, which the Python wrote, one a line.
fn named_by_the_receipt(checkout: &ToyCheckout) -> String {
    checkout
        .read(TOY)
        .lines()
        .filter(|line| line.starts_with("- ") && line.ends_with('`'))
        .map(|line| format!("{line}\n"))
        .collect()
}

#[test]
fn the_names_of_a_current_receipt_are_its_own_with_or_without_the_core() {
    let checkout = ToyCheckout::new();
    let named = named_by_the_receipt(&checkout);
    let core = "--core toy=examples/toy/out/toy";
    assert_eq!(
        names(&checkout, &format!("examples/toy MCToy.cfg {core}")).unwrap(),
        named
    );
    let without: String = named
        .lines()
        .filter(|line| !line.starts_with("- Core "))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(names(&checkout, "examples/toy MCToy.cfg").unwrap(), without);
}

#[test]
fn a_model_without_its_module_or_a_checkout_without_a_file() {
    let checkout = ToyCheckout::new();
    let missing = names(&checkout, "examples/toy Missing.cfg").unwrap_err();
    assert!(
        missing.to_string().contains("no module Missing.tla"),
        "{missing}"
    );
    checkout.remove(CHECKS);
    checkout.remove(&format!("{SPEC}/config/MCToy.cfg"));
    let lacking = names(&checkout, "examples/toy MCToy.cfg").unwrap_err();
    assert_eq!(
        lacking.to_string(),
        format!("the checkout has no MCToy.cfg, {CHECKS}")
    );
}
