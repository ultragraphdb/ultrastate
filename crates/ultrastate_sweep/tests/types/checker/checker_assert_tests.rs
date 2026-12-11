// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A run's discoveries checked against the expectations.

use crate::utils_tests::dgraph::DGraph;
use crate::utils_tests::unbounded::Unbounded;
use std::time::Duration;
use ultrastate_sweep::{DiscoveryClassification, Model, Property, SweepError};

fn graph() -> DGraph {
    DGraph::with_properties(vec![
        Property::always("below 3", |_, s| *s < 3),
        Property::sometimes("is 1", |_, s| *s == 1),
        Property::sometimes("is 9", |_, s| *s == 9),
        Property::eventually("odd", |_, s| s % 2 == 1),
    ])
    .with_path(vec![0, 1, 2])
    .with_path(vec![0, 4])
}

#[test]
fn assert_properties_names_a_counterexample_first() {
    let checker = graph().with_path(vec![2, 3]).check();
    match checker.assert_properties() {
        Err(SweepError::Discovered {
            property,
            classification,
            path,
        }) => {
            assert!(property == "below 3" || property == "odd");
            assert_eq!(classification, DiscoveryClassification::Counterexample);
            assert!(path.contains("Last state:"), "{path}");
        }
        other => panic!("expected a counterexample, got {other:?}"),
    }
}

#[test]
fn assert_properties_names_a_missing_example() {
    let checker = DGraph::with_properties(vec![
        Property::always("below 3", |_, s| *s < 3),
        Property::sometimes("is 9", |_, s| *s == 9),
    ])
    .with_path(vec![0, 1, 2])
    .check();
    assert_eq!(
        checker.assert_properties(),
        Err(SweepError::NotDiscovered { property: "is 9" })
    );
}

#[test]
fn assert_properties_passes_a_run_that_meets_every_expectation() {
    let checker = DGraph::with_properties(vec![
        Property::always("below 3", |_, s| *s < 3),
        Property::sometimes("is 1", |_, s| *s == 1),
        Property::eventually("odd", |_, s| s % 2 == 1),
    ])
    .with_path(vec![0, 1, 2, 1])
    .check();
    assert_eq!(checker.assert_properties().unwrap().states(), 3);
}

#[test]
fn an_incomplete_run_fails_every_assertion_without_a_discovery() {
    let checker = Unbounded
        .checker()
        .timeout(Duration::from_millis(50))
        .spawn_bfs()
        .join();
    assert!(matches!(
        checker.assert_properties(),
        Err(SweepError::Bounded { .. })
    ));
    assert!(matches!(
        checker.assert_no_discovery("true"),
        Err(SweepError::Bounded { .. })
    ));
    assert!(checker.assert_any_discovery("depth 2").is_ok());
}

#[test]
fn assert_any_discovery_names_an_unknown_property() {
    let checker = graph().check();
    assert_eq!(
        checker.assert_any_discovery("absent").unwrap_err(),
        SweepError::UnknownProperty { property: "absent" }
    );
    assert_eq!(
        checker.assert_any_discovery("is 9").unwrap_err(),
        SweepError::NotDiscovered { property: "is 9" }
    );
    assert_eq!(
        checker.assert_any_discovery("is 1").unwrap().into_states(),
        vec![0, 1]
    );
}

#[test]
fn assert_no_discovery_names_an_unexpected_example() {
    let checker = graph().check();
    assert!(matches!(
        checker.assert_no_discovery("is 1"),
        Err(SweepError::Discovered {
            property: "is 1",
            classification: DiscoveryClassification::Example,
            ..
        })
    ));
    checker.assert_no_discovery("is 9").unwrap();
}

#[test]
fn assert_no_discovery_names_an_unknown_property() {
    let checker = graph().check();
    assert_eq!(
        checker.assert_no_discovery("absent").unwrap_err(),
        SweepError::UnknownProperty { property: "absent" }
    );
}

#[test]
fn assert_discovery_accepts_another_discovery() {
    let checker = graph().with_path(vec![0, 5, 1]).check();
    checker.assert_discovery("is 1", &[5, 1]).unwrap();
    checker.assert_discovery("below 3", &[5]).unwrap();
    checker.assert_discovery("odd", &[4]).unwrap();
}

#[test]
fn assert_discovery_rejects_actions_that_are_no_discovery() {
    let checker = graph().check();
    let error = checker.assert_discovery("is 1", &[4]).unwrap_err();
    assert!(matches!(
        error,
        SweepError::InvalidDiscovery {
            property: "is 1",
            ..
        }
    ));
    let rejected = checker.assert_discovery("below 3", &[1]).unwrap_err();
    assert!(matches!(
        rejected,
        SweepError::InvalidDiscovery {
            property: "below 3",
            ..
        }
    ));
    assert_eq!(
        checker.assert_discovery("is 9", &[1]).unwrap_err(),
        SweepError::NotDiscovered { property: "is 9" }
    );
}

#[test]
fn assert_discovery_says_why_an_eventually_counterexample_is_invalid() {
    let checker = graph().check();
    match checker.assert_discovery("odd", &[1]) {
        Err(SweepError::InvalidDiscovery { reason, .. }) => {
            assert!(reason.contains("satisfies eventually property"), "{reason}");
            assert!(reason.contains("nonterminal"), "{reason}");
        }
        other => panic!("expected an invalid discovery, got {other:?}"),
    }
}

/// A count from 0 that may step up, within 2, or wait; it never reaches
/// 5. Every state offers both actions; at 2 neither leads to a next state
/// within the boundary.
struct Capped;

impl Model for Capped {
    type State = u8;
    type Action = Option<u8>;

    fn init_states(&self) -> Vec<u8> {
        vec![0]
    }

    fn actions(&self, _: &u8, actions: &mut Vec<Option<u8>>) {
        actions.extend([Some(1), None]);
    }

    fn next_state(&self, state: &u8, action: Option<u8>) -> Option<u8> {
        action.map(|step| state + step)
    }

    fn within_boundary(&self, state: &u8) -> bool {
        *state <= 2
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("reaches 5", |_, s| *s == 5)]
    }
}

#[test]
fn assert_discovery_takes_a_state_without_next_state_within_the_boundary_as_terminal() {
    let checker = Capped.checker().spawn_bfs().join();
    let found = checker.assert_any_discovery("reaches 5").unwrap();
    assert_eq!(found.clone().into_states(), vec![0, 1, 2]);
    checker
        .assert_discovery("reaches 5", &found.into_actions())
        .unwrap();
    match checker.assert_discovery("reaches 5", &[Some(1)]) {
        Err(SweepError::InvalidDiscovery { reason, .. }) => {
            assert!(reason.contains("nonterminal"), "{reason}");
        }
        other => panic!("expected an invalid discovery, got {other:?}"),
    }
}
