// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The lines of `conformance/refused/checks.txt` for this crate, held to the errors these tests
//! plant: each error has a line for each check that refuses it, each line an error, and each check
//! refuses its errors.

use std::collections::BTreeSet;

use super::check_crate_fixtures_edges as edges;
use super::check_crate_fixtures_plants::{PLANTED, PLANTS};
use super::check_crate_fixtures_receipt::{self as receipt, receipt_of};
use super::check_workspace::refused_list;
use super::report;

/// The errors planted other than in generated code: the check, the error, and the test that plants
/// it and holds the check to refusing it.
const OTHERS: [(&str, &str, fn()); 5] = [
    (
        "edges",
        "a specification whose Next does not evaluate",
        edges::a_state_the_oracle_cannot_evaluate_next_on_fails_the_successor_sets,
    ),
    (
        "edges",
        "a specification whose Init does not evaluate",
        edges::initial_states_the_oracle_cannot_evaluate_fail_the_successor_sets,
    ),
    (
        "receipt",
        "a specification that violates an invariant",
        receipt::a_failing_check_writes_no_receipt_and_names_the_failure,
    ),
    (
        "receipt",
        "a specification that steps by another relation than Next",
        receipt::a_specification_that_explores_other_steps_than_next_fails_the_receipt,
    ),
    (
        "receipt",
        "a bug control that the checks accept",
        receipt::a_control_the_checks_do_not_catch_fails_the_receipt,
    ),
];

/// The bug control of the Synod, which `check_crate_bug_control` holds to these checks in a
/// release build.
const CONTROL: [(&str, &str); 2] = [
    ("steps", "a priest who votes below the ballot he promised"),
    ("edges", "a priest who votes below the ballot he promised"),
];

#[test]
fn the_list_names_each_planted_error_and_no_other() {
    let path = refused_list();
    let text = std::fs::read_to_string(path).unwrap();
    let listed: Vec<(&str, &str)> = text
        .lines()
        .filter_map(|line| line.strip_prefix("ultrastate_codegen\t"))
        .map(|line| line.split_once('\t').unwrap())
        .collect();
    let in_code = (PLANTS.iter())
        .flat_map(|plant| plant.refused.iter().map(|(check, _)| (*check, plant.error)));
    let planted: Vec<(&str, &str)> = in_code
        .chain(OTHERS.map(|(check, error, _)| (check, error)))
        .chain(CONTROL)
        .collect();
    let (lines, errors): (BTreeSet<_>, BTreeSet<_>) =
        (listed.iter().collect(), planted.iter().collect());
    let unlisted: Vec<_> = errors.difference(&lines).collect();
    assert!(unlisted.is_empty(), "planted and not listed: {unlisted:#?}");
    let unplanted: Vec<_> = lines.difference(&errors).collect();
    assert!(
        unplanted.is_empty(),
        "listed and not planted: {unplanted:#?}"
    );
    assert_eq!(lines.len(), listed.len(), "a line is given twice");
    assert_eq!(errors.len(), planted.len(), "two errors share a name");
}

#[test]
fn each_check_refuses_the_errors_planted_in_generated_code() {
    for (name, _, _) in PLANTED {
        assert!(PLANTS.iter().any(|plant| plant.name == name), "{name}");
    }
    for plant in &PLANTS {
        for &(check, failure) in plant.refused {
            let (printed, code) = if check == "receipt" {
                receipt_of(plant.name, &format!("refused_{}", plant.name))
            } else {
                report(plant.name, &[check, "--threads=1"])
            };
            let error = plant.error;
            assert_eq!(code, Some(1), "{check} accepts {error}:\n{printed}");
            assert!(
                printed.contains(failure),
                "{check} refuses {error} without `{failure}`:\n{printed}"
            );
        }
    }
}

#[test]
fn each_check_refuses_the_errors_planted_in_specifications_and_controls() {
    for (check, error, refuses) in OTHERS {
        println!("{check} must refuse {error}");
        refuses();
    }
}
