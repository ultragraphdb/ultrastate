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
