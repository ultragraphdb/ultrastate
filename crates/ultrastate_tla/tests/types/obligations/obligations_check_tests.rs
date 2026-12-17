// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Which check each arm takes: joint, abstracted, vacuous, or none within the budget.

use std::time::{Duration, Instant};

use ultrastate_tla::{ObligationError, ObligationSettings, Obligations};

use crate::utils_tests::process::{fixture_model, in_own_process, synod};
use crate::utils_tests::synod_model;

fn synod_obligations(settings: ObligationSettings) -> Obligations<'static> {
    Obligations::new(synod_model(), settings).unwrap()
}

/// The obligations of the abstraction fixture with `settings`.
pub fn abstraction(settings: ObligationSettings, body: impl FnOnce(&Obligations<'_>)) {
    let model = fixture_model("ObligationAbstraction");
    body(&Obligations::new(&model, settings).unwrap());
}

#[test]
fn every_arm_of_the_synod_priest_passes() {
    let report = synod_obligations(ObligationSettings::new())
        .check()
        .unwrap();
    assert_eq!(report.arms().len(), 14);
    // Over the fields each arm reads: 53,419 evaluations.
    assert_eq!(report.evaluations(), 53_419);
    assert!(report.arms().iter().all(|arm| !arm.is_abstracted()));
    // Each arm's read set is confirmed on the settings' 20,000 random nodes.
    assert!(report.arms().iter().all(|arm| arm.samples() == 20_000));
    let polling = report.arm("StartPolling").unwrap();
    // status (3) times prevVotes (10^3) times the 16 events: 4 quorums times 2 decrees, twice.
    assert_eq!((polling.joint(), polling.evaluations()), (48_000, 48_000));
    assert!(report.arm("Nothing").is_none());
}

#[test]
pub fn an_arm_whose_reads_do_not_decide_its_result_fails_the_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_arm_whose_reads_do_not_decide_its_result_fails_the_check",
        || {
            let model = fixture_model("Impure");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            // Every node and event passes the joint check; only the sampled check of the read
            // set sees y change between two evaluations.
            let Err(ObligationError::ReadsIncomplete { arm, .. }) = obligations.check() else {
                panic!("Impure holds")
            };
            assert_eq!(arm, "Go");
        },
    );
}

#[test]
fn start_polling_abstracted_checks_its_operators_on_their_own() {
    let obligations = synod_obligations(ObligationSettings::new().with_abstraction_limit(0));
    let report = obligations.check().unwrap();
    // StartPolling's operators abstracted: 8,571 evaluations.
    assert_eq!(report.evaluations(), 8_571);
    let polling = report.arm("StartPolling").unwrap();
    let operators: Vec<(&str, &[String], u64, usize)> = polling
        .operators()
        .iter()
        .map(|o| (o.operator(), o.fields(), o.evaluations(), o.results()))
        .collect();
    let prev_votes = ["prevVotes".to_owned()];
    assert_eq!(
        operators,
        [
            ("Senders", &prev_votes[..], 1_000, 8),
            ("MaxVoteDec", &prev_votes[..], 1_000, 3)
        ]
    );
    // status (3) times 8 times 3 results times 16 events, after 2,000 operator evaluations.
    assert_eq!(polling.evaluations(), 2_000 + 3 * 8 * 3 * 16);
    assert!(polling.spurious().is_none());
    let abstracted = report.arms().iter().filter(|arm| arm.is_abstracted());
    assert_eq!(abstracted.count(), 1);
}

#[test]
fn an_arm_is_abstracted_only_above_the_limit() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_arm_is_abstracted_only_above_the_limit",
        || {
            // Same's joint check runs 4 evaluations.
            abstraction(ObligationSettings::new().with_abstraction_limit(4), |o| {
                assert!(!o.check_arm("Same").unwrap().is_abstracted());
            });
            abstraction(ObligationSettings::new().with_abstraction_limit(3), |o| {
                assert!(o.check_arm("Same").unwrap().is_abstracted());
            });
        },
    );
}

#[test]
fn an_arm_whose_tag_has_no_event_holds_at_once() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_arm_whose_tag_has_no_event_holds_at_once",
        || {
            let model = fixture_model("EmptyEvent");
            let started = Instant::now();
            let report = Obligations::new(&model, ObligationSettings::new())
                .unwrap()
                .check()
                .unwrap();
            assert!(started.elapsed() < Duration::from_secs(30));
            let go = report.arm("Go").unwrap();
            assert_eq!((go.joint(), go.evaluations(), go.samples()), (0, 0, 0));
            assert_eq!(report.arm("Stop").unwrap().evaluations(), 1);
        },
    );
}

#[test]
pub fn an_arm_that_fits_no_check_names_its_products() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_arm_that_fits_no_check_names_its_products",
        || {
            // Jointly, without operators to abstract, past the budget.
            abstraction(ObligationSettings::new().with_budget(2), |o| {
                let error = o.check_arm("Same").unwrap_err();
                let expected = "the arm Same needs 4 evaluations jointly; the budget is 2";
                assert_eq!(error.to_string(), expected);
            });
            // An operator's own check past the budget.
            let settings = ObligationSettings::new().with_abstraction_limit(0);
            abstraction(settings.with_budget(3), |o| {
                let Err(ObligationError::OverBudget { abstracted, .. }) = o.check_arm("Same")
                else {
                    panic!("Same fits the budget")
                };
                assert_eq!(abstracted, Some(4));
            });
            // The abstracted arm past the budget, the joint check within it.
            abstraction(settings.with_budget(10), |o| {
                let report = o.check_arm("Same").unwrap();
                assert!(!report.is_abstracted());
                assert_eq!(report.evaluations(), 4);
            });
        },
    );
}

#[test]
pub fn an_operator_past_the_result_limit_is_not_abstracted() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_operator_past_the_result_limit_is_not_abstracted",
        || {
            // Parity and Other have 2 results each; Apart's joint check runs 32 evaluations.
            let settings = ObligationSettings::new()
                .with_abstraction_limit(0)
                .with_result_limit(1);
            abstraction(settings, |o| {
                let confirmed = o.check_arm("Apart").unwrap_err();
                assert!(
                    matches!(confirmed, ObligationError::Failed(_)),
                    "{confirmed}"
                );
            });
            abstraction(settings.with_budget(20), |o| {
                let expected = ObligationError::TooManyResults {
                    arm: "Apart".to_owned(),
                    operator: "Parity".to_owned(),
                    limit: 1,
                    joint: 32,
                    budget: 20,
                };
                assert_eq!(o.check_arm("Apart"), Err(expected));
            });
            abstraction(settings.with_result_limit(2).with_budget(20), |o| {
                let Err(ObligationError::OverBudget { abstracted, .. }) = o.check_arm("Apart")
                else {
                    panic!("Apart fits the budget")
                };
                assert_eq!(abstracted, Some(8));
            });
        },
    );
}

#[test]
fn an_operator_with_many_results_does_not_hold_them_all() {
    let peak_mb = in_own_process(
        module_path!(),
        "an_operator_with_many_results_does_not_hold_them_all",
        || {
            // Id has 10^6 distinct results; the joint check runs 10^6 evaluations.
            let model = fixture_model("ManyResults");
            let settings = ObligationSettings::new().with_abstraction_limit(1_000);
            let obligations = Obligations::new(&model, settings).unwrap();
            let report = obligations.check_arm("Go").unwrap();
            assert!(!report.is_abstracted());
            assert_eq!(report.evaluations(), 1_000_000);
        },
    );
    assert!(peak_mb < 200, "{peak_mb} MB");
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "60 s holds in release only: cargo test --release -p ultrastate_tla"
)]
fn the_synod_priest_at_five_priests_finishes_within_a_minute() {
    let peak_mb = in_own_process(
        module_path!(),
        "the_synod_priest_at_five_priests_finishes_within_a_minute",
        || {
            let model = synod("five_priests", &[], 5, 3, 2);
            let started = Instant::now();
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            let report = obligations.check().unwrap();
            let elapsed = started.elapsed();
            println!(
                "{} evaluations in {:.2} s",
                report.evaluations(),
                elapsed.as_secs_f64()
            );
            assert!(elapsed < Duration::from_secs(60), "{elapsed:?}");
            assert_eq!(report.evaluations(), 8_344_199);
            let polling = report.arm("StartPolling").unwrap();
            let results: Vec<(&str, usize)> = polling
                .operators()
                .iter()
                .map(|operator| (operator.operator(), operator.results()))
                .collect();
            assert_eq!(results, [("Senders", 32), ("MaxVoteDec", 4)]);
            assert_eq!(polling.operators()[0].evaluations(), 4_084_101);
            assert!(polling.spurious().is_none());
            let abstracted: Vec<&str> = report
                .arms()
                .iter()
                .filter(|arm| arm.is_abstracted())
                .map(|arm| arm.tag())
                .collect();
            assert_eq!(abstracted, ["StartPolling"]);
        },
    );
    println!("peak {peak_mb} MB");
    assert!(peak_mb < 64, "{peak_mb} MB");
}
