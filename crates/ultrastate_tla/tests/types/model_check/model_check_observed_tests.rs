// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `tla-rs`'s model check with its states and successors shown to an observer: the check of
//! `ModelCheck::run`, and the successors of the oracle.

use std::sync::{Arc, Mutex};

use ultrastate_tla::{ModelCheck, Oracle, TlaModel, Value, ValueKey};

use crate::utils_tests::fixture;
use crate::utils_tests::process::in_own_process;

type State = Arc<[Value]>;

/// The model of the fixture `name`.
fn model(name: &str) -> TlaModel {
    TlaModel::load(&fixture(&format!("model_check/{name}.cfg"))).unwrap()
}

/// The observed check of `model` on `workers` threads, with each state shown and its successors.
fn observed(model: &TlaModel, workers: usize) -> (ModelCheck, Vec<(State, Vec<State>)>) {
    let shown = Mutex::new(Vec::new());
    let check = ModelCheck::run_observed(model, workers, |state, successors| {
        let mut states = shown.lock().unwrap();
        states.push((Arc::clone(state), successors.to_vec()));
    });
    (check, shown.into_inner().unwrap())
}

fn keys(states: &[State]) -> Vec<ValueKey> {
    states
        .iter()
        .map(|state| ValueKey::of_state(state).unwrap())
        .collect()
}

#[test]
fn each_state_is_shown_once_with_the_oracles_successors_in_order() {
    let _peak_mb = in_own_process(
        module_path!(),
        "each_state_is_shown_once_with_the_oracles_successors_in_order",
        || {
            let model = model("StepOnce");
            let oracle = Oracle::new(&model).unwrap();
            for workers in [1, 4] {
                let (check, shown) = observed(&model, workers);
                let plain = ModelCheck::run(&model, workers);
                assert!(check.passes() && plain.passes(), "{check:?}");
                assert_eq!(check.distinct(), Some(25));
                assert_eq!(
                    (check.distinct(), check.generated(), check.depth()),
                    (plain.distinct(), plain.generated(), plain.depth())
                );
                // Five counts times two events, each computed once.
                assert_eq!(check.steps_computed(), Some(10));
                assert_eq!(plain.steps_computed(), None);
                let states: Vec<State> = shown.iter().map(|(s, _)| Arc::clone(s)).collect();
                let distinct = keys(&states);
                for (i, key) in distinct.iter().enumerate() {
                    assert!(!distinct[..i].contains(key), "{}", key.value());
                }
                assert_eq!(states.len(), 25);
                let mut successors = 0_u64;
                for (state, next) in &shown {
                    assert_eq!(keys(next), keys(&oracle.successors(state).unwrap()));
                    successors += u64::try_from(next.len()).unwrap();
                }
                assert_eq!(check.generated(), Some(successors + 1));
            }
        },
    );
}

#[test]
pub fn a_step_that_does_not_evaluate_fails_the_observed_check_as_the_plain_one() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_step_that_does_not_evaluate_fails_the_observed_check_as_the_plain_one",
        || {
            let model = model("StepFails");
            for workers in [1, 4] {
                let (check, shown) = observed(&model, workers);
                let plain = ModelCheck::run(&model, workers);
                assert!(!check.passes() && !plain.passes());
                assert_eq!(check.status(), plain.status());
                let message = check.message().unwrap();
                assert!(message.contains("Step does not evaluate"), "{message}");
                // No state whose successors fail is shown.
                for (state, _) in &shown {
                    assert!(!format!("{}", state[0]).contains('3'), "{}", state[0]);
                }
            }
        },
    );
}

#[test]
fn a_model_without_step_is_observed_with_nothing_shared() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_model_without_step_is_observed_with_nothing_shared",
        || {
            let (check, shown) = observed(&model("Climb"), 2);
            assert_eq!(check, ModelCheck::run(&model("Climb"), 2));
            assert_eq!(check.steps_computed(), None);
            let counts: Vec<usize> = shown.iter().map(|(_, next)| next.len()).collect();
            assert_eq!(counts, [1, 1, 0]);
        },
    );
}

#[test]
pub fn a_violated_invariant_fails_the_observed_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_violated_invariant_fails_the_observed_check",
        || {
            let (check, shown) = observed(&model("ClimbLow"), 4);
            assert_eq!(check.status(), "invariant-violation");
            assert_eq!(check.violation(), Some("Low"));
            assert!(!shown.is_empty());
        },
    );
}

/// The observed check of the fixture `name`, which ends with `status`, naming `violation`.
fn fails(name: &str, status: &str, violation: Option<&str>) -> ModelCheck {
    let (check, _) = observed(&model(name), 2);
    assert!(!check.passes(), "{check:?}");
    assert_eq!((check.status(), check.violation()), (status, violation));
    check
}

#[test]
pub fn a_violated_property_of_every_state_fails_the_observed_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_violated_property_of_every_state_fails_the_observed_check",
        || {
            let check = fails("ClimbHigh", "invariant-violation", Some("AlwaysLow"));
            assert_eq!(check.state_properties(), ["AlwaysLow"]);
        },
    );
}

#[test]
pub fn a_violated_action_property_fails_the_observed_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_violated_action_property_fails_the_observed_check",
        || {
            let check = fails("ClimbSkips", "liveness-violation", Some("Skips"));
            assert_eq!(check.action_properties(), ["Skips"]);
        },
    );
}

#[test]
pub fn a_violated_property_of_the_initial_states_fails_the_observed_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_violated_property_of_the_initial_states_fails_the_observed_check",
        || {
            let check = fails("ClimbStart", "liveness-violation", Some("StartsAtOne"));
            assert_eq!(check.initial_predicates(), ["StartsAtOne"]);
        },
    );
}

#[test]
pub fn a_violated_temporal_property_fails_the_observed_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_violated_temporal_property_fails_the_observed_check",
        || {
            let check = fails("ClimbWaits", "liveness-violation", None);
            assert_eq!(check.temporal_properties(), ["Reaches"]);
        },
    );
}

#[test]
pub fn a_deadlock_fails_the_observed_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_deadlock_fails_the_observed_check",
        || {
            let check = fails("ClimbStops", "deadlock", None);
            assert!(check.checks_deadlock());
        },
    );
}
