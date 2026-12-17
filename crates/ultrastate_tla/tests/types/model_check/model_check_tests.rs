// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `tla-rs`'s model check of the counter fixtures in `tests/fixtures/model_check`, each in a
//! process of its own.

use std::path::PathBuf;

use ultrastate_tla::{ModelCheck, TlaModel};

use crate::utils_tests::process::in_own_process;

/// The model check of the fixture `name`, from `name.cfg`, on `workers` threads.
fn checked(name: &str, workers: usize) -> ModelCheck {
    let config = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/model_check")
        .join(format!("{name}.cfg"));
    ModelCheck::run(&TlaModel::load(&config).unwrap(), workers)
}

#[test]
fn a_passing_model_reports_tla_rs_counts_and_each_part_it_checked() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_passing_model_reports_tla_rs_counts_and_each_part_it_checked",
        || {
            let check = checked("Climb", 0);
            assert!(check.passes(), "{check:?}");
            assert_eq!(check.status(), "success");
            assert_eq!(
                (check.distinct(), check.generated(), check.depth()),
                (Some(3), Some(3), Some(3))
            );
            assert_eq!(check.violation(), None);
            assert_eq!(check.message(), None);
            assert_eq!(check.invariants(), ["TypeOK"]);
            assert_eq!(check.properties(), ["Climbs", "Below"]);
            assert_eq!(check.initial_predicates(), ["Climbs"]);
            assert_eq!(check.action_properties(), ["Climbs"]);
            assert_eq!(check.state_properties(), ["Below"]);
            assert!(check.temporal_properties().is_empty());
            assert_eq!(check.refined_module("Climbs"), None);
            assert!(!check.checks_deadlock());
            assert_eq!(check.init(), ["Init"]);
            assert_eq!(check.next(), Some("Next"));
            assert!(check.explores_init_and_next());
        },
    );
}

#[test]
fn a_violated_invariant_fails_and_is_named() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_violated_invariant_fails_and_is_named",
        || {
            let check = checked("ClimbLow", 4);
            assert!(!check.passes());
            assert_eq!(check.status(), "invariant-violation");
            assert_eq!(check.violation(), Some("Low"));
            assert_eq!(check.distinct(), None);
            assert_eq!(check.invariants(), ["TypeOK", "Low"]);
            assert!(check.checks_deadlock());
        },
    );
}

#[test]
fn a_violated_action_property_fails() {
    let _peak_mb = in_own_process(module_path!(), "a_violated_action_property_fails", || {
        let check = checked("ClimbSkips", 2);
        assert!(!check.passes());
        assert_eq!(check.status(), "liveness-violation");
        assert_eq!(check.violation(), Some("Skips"));
        assert_eq!(check.action_properties(), ["Skips"]);
        assert!(check.initial_predicates().is_empty());
    });
}

#[test]
fn a_temporal_property_is_left_to_liveness_checking_under_fairness() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_temporal_property_is_left_to_liveness_checking_under_fairness",
        || {
            let check = checked("ClimbFair", 2);
            assert!(check.passes(), "{check:?}");
            assert_eq!(check.temporal_properties(), ["Reaches"]);
            assert!(check.action_properties().is_empty());
            assert!(check.initial_predicates().is_empty());
            assert_eq!(check.distinct(), Some(3));
            // Fair's fairness is no part of the initial predicate or the next-state relation.
            assert!(check.explores_init_and_next());
        },
    );
}

#[test]
pub fn a_property_of_an_instances_definitions_names_the_module_it_refines() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_property_of_an_instances_definitions_names_the_module_it_refines",
        || {
            let check = checked("Mirror", 1);
            assert!(check.passes(), "{check:?}");
            assert_eq!(
                check.properties(),
                ["Refines", "Mixed", "OnlyInit", "Steps"]
            );
            assert_eq!(
                check.initial_predicates(),
                ["Refines", "Mixed", "OnlyInit", "Steps"]
            );
            assert_eq!(check.action_properties(), ["Refines", "Mixed", "Steps"]);
            assert_eq!(check.refined_module("Refines"), Some("Climb"));
            assert_eq!(check.refined_module("Mixed"), None);
            assert_eq!(check.refined_module("OnlyInit"), None);
            assert_eq!(check.refined_module("Steps"), None);
            assert_eq!(check.refined_module("Missing"), None);
        },
    );
}

#[test]
pub fn a_specification_other_than_init_and_next_is_named_and_flagged() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_specification_other_than_init_and_next_is_named_and_flagged",
        || {
            let check = checked("ClimbSlow", 1);
            assert!(check.passes(), "{check:?}");
            assert_eq!(check.distinct(), Some(2));
            assert_eq!(check.init(), ["Init"]);
            assert_ne!(check.next(), Some("Next"));
            assert!(!check.explores_init_and_next());
        },
    );
}

#[test]
fn init_and_next_named_in_the_configuration_are_the_oracles() {
    let _peak_mb = in_own_process(
        module_path!(),
        "init_and_next_named_in_the_configuration_are_the_oracles",
        || {
            let check = checked("ClimbInitNext", 1);
            assert!(check.passes(), "{check:?}");
            assert_eq!(
                (check.init(), check.next()),
                (&["Init".to_owned()][..], Some("Next"))
            );
            assert!(check.explores_init_and_next());
        },
    );
}

/// The search of the fixture `name` passes, and is not that of `Init` and `Next`.
fn explores_another(name: &str) {
    let check = checked(name, 1);
    assert!(check.passes(), "{check:?}");
    assert_eq!(check.next(), Some("Next"));
    assert!(!check.explores_init_and_next());
}

#[test]
pub fn an_initial_predicate_other_than_init_is_flagged() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_initial_predicate_other_than_init_is_flagged",
        || {
            explores_another("ClimbNarrow");
        },
    );
}

#[test]
pub fn a_search_that_merges_states_by_a_view_is_flagged() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_search_that_merges_states_by_a_view_is_flagged",
        || {
            explores_another("ClimbView");
        },
    );
}

#[test]
pub fn a_search_that_merges_states_by_a_symmetry_is_flagged() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_search_that_merges_states_by_a_symmetry_is_flagged",
        || {
            explores_another("ClimbSymmetry");
        },
    );
}
