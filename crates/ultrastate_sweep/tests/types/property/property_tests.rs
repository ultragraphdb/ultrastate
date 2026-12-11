// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A property's parts, and the expectation and classification of a
//! discovery.

use crate::utils_tests::grid::Grid;
use ultrastate_sweep::{DiscoveryClassification, Expectation, Model, Property};

#[test]
fn holds_its_parts() {
    let property = Property::<Grid>::always("left half", |grid, s| s.0 * 2 <= grid.side);
    let copy = property.clone();
    assert_eq!(copy.name(), "left half");
    assert_eq!(copy.expectation(), Expectation::Always);
    assert!(copy.holds(&Grid { side: 2 }, &(1, 2)));
    assert!(!(copy.condition())(&Grid { side: 2 }, &(2, 0)));
    assert_eq!(
        Property::<Grid>::eventually("e", |_, _| true).expectation(),
        Expectation::Eventually
    );
    assert_eq!(
        Property::<Grid>::sometimes("s", |_, _| true).expectation(),
        Expectation::Sometimes
    );
}

#[test]
fn a_model_finds_its_property_by_name() {
    let grid = Grid { side: 1 };
    assert_eq!(grid.property("on the grid").unwrap().name(), "on the grid");
    assert!(grid.property("absent").is_none());
}

#[test]
fn a_discovery_fails_always_and_eventually_only() {
    assert!(Expectation::Always.discovery_is_failure());
    assert!(Expectation::Eventually.discovery_is_failure());
    assert!(!Expectation::Sometimes.discovery_is_failure());
    assert_eq!(
        DiscoveryClassification::from(Expectation::Sometimes),
        DiscoveryClassification::Example
    );
    assert_eq!(
        DiscoveryClassification::from(Expectation::Eventually),
        DiscoveryClassification::Counterexample
    );
    assert_eq!(DiscoveryClassification::Example.to_string(), "example");
    assert_eq!(
        DiscoveryClassification::Counterexample.to_string(),
        "counterexample"
    );
}
