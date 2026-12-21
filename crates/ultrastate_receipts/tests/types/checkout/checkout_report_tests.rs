// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::Command;

use crate::utils_tests::toy_checkout::{
    ASSUMPTION, FAR, OTHER, PLAIN, RECORD, SCHEDULED, SPEC, TOY,
};
use crate::utils_tests::{python_fixture, ToyCheckout};

/// What `check` prints on the checkout, and its exit status.
fn check(checkout: &ToyCheckout) -> (String, u8) {
    let args = [
        "check".to_owned(),
        "--root".to_owned(),
        checkout.root().display().to_string(),
    ];
    let command = Command::parse(&args, checkout.root()).unwrap();
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    let status = command
        .run(&mut std::io::empty(), &mut out, &mut errors)
        .unwrap();
    (String::from_utf8(out).unwrap(), status)
}

/// The lines the report prints below the record `name`.
fn lines_below(checkout: &ToyCheckout, name: &str) -> String {
    let (out, _) = check(checkout);
    let after = out.split(&format!("  {name}\n")).nth(1).unwrap();
    after
        .lines()
        .take_while(|line| line.starts_with(' '))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_report_of_a_failing_checkout_is_the_pythons() {
    let checkout = ToyCheckout::new();
    checkout.append("examples/toy/out/toy/src/lib.rs", "pub fn other() {}\n");
    checkout.edit(PLAIN);
    checkout.append(&format!("{SPEC}/config/MCFar.cfg"), "\\* another comment\n");
    checkout.keep_entries(&["MCToy"]);
    checkout.append("examples/toy/proof/ToyProof.tla", "\\* another comment\n");
    let (out, status) = check(&checkout);
    assert_eq!(
        format!("{out}exit {status}\n"),
        python_fixture("check-failing.txt")
    );
}

#[test]
fn an_edit_fails_and_is_found_before_any_other_difference() {
    for name in [TOY, OTHER, FAR, PLAIN, RECORD, SCHEDULED] {
        let checkout = ToyCheckout::new();
        checkout.edit(name);
        let (out, status) = check(&checkout);
        assert_eq!(status, 1, "{out}");
        assert!(out.contains(&format!("edited     {name}\n")), "{out}");
        assert!(out.contains(&format!("  {name} is edited: make ")), "{out}");
    }
    let checkout = ToyCheckout::new();
    checkout.edit(TOY);
    checkout.append(&format!("{SPEC}/config/MCToy.cfg"), "\n");
    assert!(!lines_below(&checkout, TOY).contains("differs"));
}

#[test]
fn a_receipt_without_its_own_hash_is_edited() {
    let checkout = ToyCheckout::new();
    let text = checkout.read(OTHER);
    let _file = checkout.put(OTHER, &text[..text.rfind("Content: ").unwrap()]);
    let (out, status) = check(&checkout);
    assert_eq!(status, 1);
    assert!(out.contains(&format!("edited     {OTHER}\n")));
}

#[test]
fn the_stale_receipt_of_a_committed_crate_fails() {
    let checkout = ToyCheckout::new();
    checkout.append("examples/toy/out/toy/src/lib.rs", "pub fn other() {}\n");
    let (out, status) = check(&checkout);
    assert_eq!(status, 1);
    assert!(out.contains("Core `toy` differs"));
    assert!(out.contains("write it again: make receipt-toy"));
    assert!(!out.contains("first generate"));
}

#[test]
fn a_changed_specification_asks_for_the_crate_first() {
    let checkout = ToyCheckout::new();
    checkout.append("examples/plain/spec/Plain.tla", "\\* more\n");
    let (out, status) = check(&checkout);
    assert_eq!(status, 1);
    assert!(out.contains("first generate its crate again"));
}

#[test]
fn a_missing_receipt_fails_only_with_a_committed_crate() {
    let checkout = ToyCheckout::new();
    checkout.remove(PLAIN);
    let (out, status) = check(&checkout);
    assert_eq!(status, 1);
    assert!(out.contains("missing    examples/plain/out/plain.receipt.md\n"));
    assert!(out.contains("write it: make receipt-plain"));
    for name in [OTHER, FAR, SCHEDULED] {
        let each = ToyCheckout::new();
        each.remove(name);
        let (report, code) = check(&each);
        assert_eq!(code, 0, "{report}");
        assert!(report.contains(&format!("missing    {name}\n")));
    }
}

#[test]
fn a_stale_record_of_a_proof_fails_and_a_missing_one_is_reported() {
    {
        let checkout = ToyCheckout::new();
        checkout.append("examples/toy/proof/ToyProof.tla", "\\* more\n");
        let (out, status) = check(&checkout);
        assert_eq!(status, 1);
        assert!(out.contains("check the proof again: make check-proofs"));
        assert!(out.contains("not proved: the proof's record is stale"));
    }
    {
        let checkout = ToyCheckout::new();
        checkout.remove(RECORD);
        let (out, status) = check(&checkout);
        assert_eq!(status, 0);
        assert!(out.contains("unchecked  examples/toy/proof/proof.receipt.md\n"));
        assert!(out.contains("proof not checked; write its first record: make check-proofs"));
        assert!(out.contains("proof not checked: it has no record"));
        assert!(!out.contains("proved, if"));
    }
}

#[test]
fn stale_receipts_without_a_committed_crate_are_reported() {
    {
        let checkout = ToyCheckout::new();
        checkout.seal(OTHER, "aaaa", "dddd");
        let (out, status) = check(&checkout);
        assert_eq!(status, 0);
        assert!(lines_below(&checkout, OTHER).contains("its core is not committed"));
        assert!(out.contains(&format!("stale      {OTHER}\n")));
    }
    {
        let checkout = ToyCheckout::new();
        checkout.append(&format!("{SPEC}/config/MCFar.cfg"), "\n");
        let (out, status) = check(&checkout);
        assert_eq!(status, 0);
        assert!(out.contains("write it again: make check-far"));
    }
}

#[test]
fn a_missing_line_of_each_kind() {
    let lines = [
        (TOY, "Configuration `MCToy.cfg`"),
        (TOY, "Module `Lib.tla`"),
        (TOY, "Core `toy`"),
        (OTHER, "Core `toy_other`"),
        (TOY, "Version `tla-rs`"),
        (TOY, "Refused errors `conformance/refused/checks.txt`"),
    ];
    for (name, key) in lines {
        let checkout = ToyCheckout::new();
        let line = checkout
            .read(name)
            .lines()
            .find(|line| line.contains(key))
            .unwrap()
            .to_owned();
        checkout.seal(name, &format!("{line}\n"), "");
        checkout.assert_not_current(&[name], "stale");
    }
}

#[test]
fn the_core_of_another_crate_and_files_that_are_gone() {
    {
        let checkout = ToyCheckout::new();
        checkout.seal(TOY, "Core `toy`", "Core `plain`");
        let (out, _) = check(&checkout);
        assert!(out.contains("it names no Core `toy`"));
        assert!(out.contains("it names Core `plain`, on which the crate does not rest"));
    }
    {
        let checkout = ToyCheckout::new();
        checkout.remove(&format!("{SPEC}/config/MCFar.cfg"));
        assert!(check(&checkout)
            .0
            .contains("Configuration `MCFar.cfg` is not in the checkout"));
    }
    {
        let checkout = ToyCheckout::new();
        checkout.remove(&format!("{SPEC}/lib/Lib.tla"));
        assert!(check(&checkout).0.contains("no module Lib in "));
    }
}

#[test]
fn proved_with_the_constants_beside_the_assumptions() {
    let checkout = ToyCheckout::new();
    for name in [TOY, OTHER] {
        let found = lines_below(&checkout, name);
        assert!(found.contains("proved, if"), "{found}");
        assert!(found.contains("constants:   N = 3, Buggy = FALSE"));
        assert!(found.contains(&format!("assumption:  {ASSUMPTION}")));
        assert!(!found.contains("# The assumptions."));
    }
    assert!(!lines_below(&checkout, FAR).contains("proved"));
    assert!(lines_below(&checkout, PLAIN).contains("no proof"));
    assert!(check(&checkout).0.contains("no proof   examples/plain\n"));
    let _file = checkout.put("examples/toy/proof/assumptions.txt", "# none\n");
    checkout.write_record();
    assert!(lines_below(&checkout, TOY).contains("assumption:  none"));
}

#[test]
fn not_proved_with_a_stale_receipt_or_without_constants() {
    {
        let checkout = ToyCheckout::new();
        checkout.append(&format!("{SPEC}/config/MCToy.cfg"), "\n");
        assert!(lines_below(&checkout, TOY).contains("not proved: the receipt is stale"));
    }
    {
        let checkout = ToyCheckout::new();
        checkout.seal(TOY, "- Bounds: N = 3, Buggy = FALSE\n", "");
        assert!(lines_below(&checkout, TOY).contains("names no constants"));
    }
}

#[test]
fn not_proved_over_another_module() {
    // The model takes `Toy` from the folder `config`, the proof from `spec`.
    let checkout = ToyCheckout::new();
    let _file = checkout.put(
        &format!("{SPEC}/config/Toy.tla"),
        "---- MODULE Toy ----\nEXTENDS Lib\n====\n",
    );
    checkout.write_crate(TOY);
    assert!(lines_below(&checkout, TOY).contains("not proved: the proof rests on another Toy.tla"));
}

#[test]
fn not_proved_without_a_shared_module() {
    let checkout = ToyCheckout::new();
    let _file = checkout.put(
        &format!("{SPEC}/config/MCToy.tla"),
        "---- MODULE MCToy ----\n====\n",
    );
    checkout.write_crate(TOY);
    assert!(lines_below(&checkout, TOY).contains("name no module in common"));
}
