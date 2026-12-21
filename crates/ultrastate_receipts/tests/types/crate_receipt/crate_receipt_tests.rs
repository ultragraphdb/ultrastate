// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_receipts::{core_sha256, CrateReceipt, Kind, Record, SpecPaths, Status};

use crate::utils_tests::toy_checkout::{FAR, OTHER, PLAIN, SPEC, TOY};
use crate::utils_tests::{python_fixture, ToyCheckout};

fn compare(checkout: &ToyCheckout, name: &str) -> (Status, Vec<String>) {
    let comparison = CrateReceipt::new(checkout.root().join(name))
        .compare(checkout.root())
        .unwrap();
    (comparison.status(), comparison.problems().to_vec())
}

#[test]
fn the_values_of_the_checkout_give_the_receipts_the_python_wrote() {
    let checkout = ToyCheckout::new();
    for name in [TOY, OTHER, FAR, PLAIN] {
        checkout.write_crate(name);
        assert_eq!(
            checkout.read(name),
            python_fixture(&format!("records/{name}.fixture")),
            "{name}"
        );
    }
}

#[test]
fn the_committed_core_of_paxos_single_has_the_hash_its_receipt_names() {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/paxos/paxos_single/out");
    let receipt = Record::read(&out.join("paxos_single.receipt.md"))
        .unwrap()
        .unwrap();
    let named = receipt
        .named()
        .into_iter()
        .find(|line| line.kind() == Kind::Core)
        .unwrap();
    assert_eq!(
        core_sha256(&out.join("paxos_single")).unwrap().as_deref(),
        Some(named.value())
    );
}

#[test]
fn the_crate_of_a_receipt_is_its_name_without_two_suffixes() {
    for (file, folder) in [
        ("o/toy.receipt.md", "o/toy"),
        ("o/toy_far.exploration.md", "o/toy_far"),
        ("o/a.b.receipt.md", "o/a.b"),
        ("o/.hidden.receipt.md", "o/.hidden"),
        ("o/plain", "o/plain"),
        ("o/one.md", "o/one"),
        ("o/ends.", "o/ends."),
    ] {
        assert_eq!(
            CrateReceipt::new(file).crate_folder(),
            Path::new(folder),
            "{file}"
        );
    }
    assert_eq!(
        CrateReceipt::new("o/toy.receipt.md").file(),
        Path::new("o/toy.receipt.md")
    );
}

#[test]
fn a_missing_or_edited_receipt() {
    let checkout = ToyCheckout::new();
    checkout.remove(TOY);
    assert_eq!(compare(&checkout, TOY), (Status::Missing, Vec::new()));
    checkout.restore(TOY);
    checkout.edit(TOY);
    let (status, problems) = compare(&checkout, TOY);
    assert_eq!(status, Status::Edited);
    assert_eq!(
        problems,
        ["it was edited: its text does not have the SHA-256 its last line holds"]
    );
}

#[test]
fn a_receipt_names_one_configuration() {
    {
        let checkout = ToyCheckout::new();
        checkout.seal(TOY, "- Configuration `MCToy.cfg`", "- Module `MCToy.cfg`");
        assert_eq!(
            compare(&checkout, TOY),
            (
                Status::Stale,
                vec!["it names 0 configurations, not one".to_owned()]
            )
        );
    }
    {
        let checkout = ToyCheckout::new();
        checkout.seal(TOY, "- Module `Lib.tla`", "- Configuration `Lib.tla`");
        assert_eq!(
            compare(&checkout, TOY).1,
            ["it names 2 configurations, not one"]
        );
    }
}

#[test]
fn a_receipt_without_paths_or_model() {
    {
        let checkout = ToyCheckout::new();
        checkout.remove(&format!("examples/toy/{}", SpecPaths::FILE));
        assert_eq!(compare(&checkout, TOY).1, ["no config.path at or above it"]);
    }
    {
        let checkout = ToyCheckout::new();
        checkout.remove(&format!("{SPEC}/config/MCToy.tla"));
        assert_eq!(
            compare(&checkout, TOY).1,
            ["no module MCToy.tla in config.path's folder `config`"]
        );
    }
    {
        let checkout = ToyCheckout::new();
        checkout.replace("Cargo.toml", "rev", "commit");
        assert_eq!(
            compare(&checkout, TOY).1,
            ["Cargo.toml pins 0 commits of tla-rs, not one"]
        );
    }
}

#[test]
fn a_line_given_twice_is_compared_line_by_line() {
    {
        let checkout = ToyCheckout::new();
        let text = checkout.read(TOY);
        let line = text
            .lines()
            .find(|line| line.starts_with("- Core"))
            .unwrap()
            .to_owned();
        checkout.seal(TOY, &line, &format!("{line}\n{line}"));
        assert_eq!(compare(&checkout, TOY).0, Status::Current);
    }
    {
        let checkout = ToyCheckout::new();
        checkout.seal(TOY, "## Run", "- Row `R`: `1`\n- Row `R`: `2`\n\n## Run");
        let problems = compare(&checkout, TOY).1;
        assert_eq!(
            problems,
            [
                "it names Row `R`, on which the crate does not rest",
                "Row `R` differs: the receipt names 1, the checkout has 2"
            ]
        );
    }
}

#[test]
fn an_uncommitted_core_stands_as_its_receipt_names_it() {
    let checkout = ToyCheckout::new();
    checkout.seal(OTHER, "Core `toy_other`: `cccc", "Core `toy_other`: `dddd");
    assert_eq!(compare(&checkout, OTHER).0, Status::Current);
    let receipt = CrateReceipt::new(checkout.root().join(OTHER));
    assert!(!receipt.committed());
    assert!(CrateReceipt::new(checkout.root().join(TOY)).committed());
}

#[test]
fn the_checkout_values_in_order() {
    let checkout = ToyCheckout::new();
    let values = CrateReceipt::new(checkout.root().join(OTHER))
        .checkout("MCOther.cfg", checkout.root())
        .unwrap();
    let keys: Vec<String> = values
        .iter()
        .map(|((kind, name), _)| format!("{kind} {name}"))
        .collect();
    let wanted = [
        "Configuration MCOther.cfg",
        "Module MCOther.tla",
        "Module Toy.tla",
        "Module Lib.tla",
        "Core toy_other",
        "Version tla-rs",
        "Refused errors conformance/refused/checks.txt",
    ];
    assert_eq!(keys, wanted);
    assert_eq!(values[4].1, None);
    assert_eq!(values[5].1.as_deref(), Some("aaaa"));
}
