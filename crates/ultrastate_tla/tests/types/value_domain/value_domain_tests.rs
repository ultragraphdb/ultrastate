// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The domains of the fields of `Node` and of the events, sized before they are listed.

use std::time::{Duration, Instant};

use ultrastate_tla::{ObligationError, ObligationSettings, Obligations, Refusal};

use crate::utils_tests::process::{fixture_model, in_own_process};

#[test]
fn a_domain_past_two_to_the_128_is_refused_before_it_is_listed() {
    let peak_mb = in_own_process(
        module_path!(),
        "a_domain_past_two_to_the_128_is_refused_before_it_is_listed",
        || {
            let model = fixture_model("SubsetDomain");
            let started = Instant::now();
            let Err(ObligationError::Types(error)) =
                Obligations::new(&model, ObligationSettings::new())
            else {
                panic!("SubsetDomain was accepted")
            };
            assert!(started.elapsed() < Duration::from_secs(10));
            let Refusal::UnsupportedType(why) = error.refusal() else {
                panic!("{error}")
            };
            assert!(why.ends_with("has more than 2^128 values"), "{why}");
        },
    );
    assert!(peak_mb < 100, "{peak_mb} MB");
}

/// Listing the 2^31 values of `Time` would take 34 GB.
#[test]
fn the_values_of_an_interval_are_not_listed() {
    let peak_mb = in_own_process(
        module_path!(),
        "the_values_of_an_interval_are_not_listed",
        || {
            let model = fixture_model("WideDomain");
            let report = Obligations::new(&model, ObligationSettings::new())
                .and_then(|obligations| obligations.check())
                .unwrap();
            assert_eq!(report.arms().len(), 1);
        },
    );
    assert!(peak_mb < 100, "{peak_mb} MB");
}

#[test]
fn a_domain_of_a_type_numbers_its_values() {
    let name = "a_domain_of_a_type_numbers_its_values";
    let _mb = in_own_process(module_path!(), name, || {
        let models = crate::utils_tests::raft_models();
        let node = models[0].type_of("Node").unwrap();
        let domain = ultrastate_tla::ValueDomain::new(&models[0], &node).unwrap();
        // 2 ids, 2 terms, 2 truth values of leads, 3 targets and 2 of stand.
        assert_eq!(domain.size(), 48);
        let first = domain.get(0).unwrap();
        assert!(first.apply(&ultrastate_tla::Value::str("me")).is_ok());
        assert!(domain.get(47).is_some() && domain.get(48).is_none());
    });
}
