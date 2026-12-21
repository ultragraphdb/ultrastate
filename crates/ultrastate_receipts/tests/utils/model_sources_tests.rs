// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{model_sources, Kind, SpecPaths, CHECKS};

use crate::utils_tests::ToyCheckout;

#[test]
fn the_sources_of_a_model_in_the_order_a_receipt_names_them() {
    let checkout = ToyCheckout::new();
    let paths = SpecPaths::read(&checkout.root().join("examples/toy")).unwrap();
    let core = checkout.root().join("examples/toy/out/toy");
    let found = model_sources(&paths, "MCToy.cfg", Some(("toy", &core)), checkout.root()).unwrap();
    let keys: Vec<(Kind, &str)> = found
        .iter()
        .map(|((kind, name), _)| (*kind, name.as_str()))
        .collect();
    assert_eq!(
        keys,
        [
            (Kind::Configuration, "MCToy.cfg"),
            (Kind::Module, "MCToy.tla"),
            (Kind::Module, "Toy.tla"),
            (Kind::Module, "Lib.tla"),
            (Kind::Core, "toy"),
            (Kind::Version, "tla-rs"),
            (Kind::RefusedErrors, CHECKS),
        ]
    );
    assert!(found.iter().all(|(_, value)| value.is_some()));
    let without = model_sources(&paths, "MCToy.cfg", None, checkout.root()).unwrap();
    assert_eq!(without.len(), found.len() - 1);
    assert!(without.iter().all(|((kind, _), _)| *kind != Kind::Core));
}

#[test]
fn a_model_without_its_module_or_a_checkout_without_the_pin() {
    let checkout = ToyCheckout::new();
    let paths = SpecPaths::read(&checkout.root().join("examples/toy")).unwrap();
    let missing = model_sources(&paths, "Missing", None, checkout.root()).unwrap_err();
    assert_eq!(
        missing.to_string(),
        format!(
            "no module Missing.tla in {}'s folder `config`",
            SpecPaths::FILE
        )
    );
    let _file = checkout.put("Cargo.toml", "[workspace]\n");
    assert!(model_sources(&paths, "MCToy.cfg", None, checkout.root()).is_err());
}
