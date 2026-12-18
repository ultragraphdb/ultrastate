// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A run's discoveries held to its properties' expectations.

use crate::utils_tests::arrows::Arrows;
use crate::utils_tests::endless::Endless;
use std::time::Duration;
use ultrastate_sweep::{DiscoveryClassification, Model, Property, SweepError};

/// Each kind of property, on 0, 1, 2 and 0, 4: "under 3" fails at 4, "at 1" holds at 1,
/// "at 9" nowhere, and "odd" never holds on 0, 4.
fn arrows() -> Arrows {
    Arrows::new(vec![
        Property::always("under 3", |_, s| *s < 3),
        Property::sometimes("at 1", |_, s| *s == 1),
        Property::sometimes("at 9", |_, s| *s == 9),
        Property::eventually("odd", |_, s| s % 2 == 1),
    ])
    .walk(&[0, 1, 2])
    .walk(&[0, 4])
}

#[test]
fn assert_properties_names_the_first_counterexample_in_the_models_order() {
    // "odd" has a counterexample as well, 0, 4.
    let error = arrows().check().assert_properties().unwrap_err();
    let SweepError::Discovered {
        property,
        classification,
        path,
    } = error
    else {
        panic!("expected a counterexample, got {error:?}");
    };
    assert_eq!(property, "under 3");
    assert_eq!(classification, DiscoveryClassification::Counterexample);
    assert_eq!(path, "Path[1]:\n- 4\nLast state: 4");
}

#[test]
fn assert_properties_names_an_eventually_counterexample() {
    let checker = Arrows::new(vec![Property::eventually("odd", |_, s| s % 2 == 1)])
        .walk(&[0, 2])
        .check();
    let error = checker.assert_properties().unwrap_err();
    assert!(
        matches!(
            error,
            SweepError::Discovered {
                property: "odd",
                ..
            }
        ),
        "{error:?}"
    );
}

#[test]
fn assert_properties_names_a_sometimes_property_without_an_example() {
    let checker = Arrows::new(vec![
        Property::always("under 3", |_, s| *s < 3),
        Property::sometimes("at 1", |_, s| *s == 1),
        Property::sometimes("at 9", |_, s| *s == 9),
    ])
    .walk(&[0, 1, 2])
    .check();
    assert_eq!(
        checker.assert_properties(),
        Err(SweepError::NotDiscovered { property: "at 9" })
    );
}

#[test]
fn assert_properties_passes_a_run_that_meets_every_expectation() {
    let checker = Arrows::new(vec![
        Property::always("under 3", |_, s| *s < 3),
        Property::sometimes("at 1", |_, s| *s == 1),
        Property::eventually("odd", |_, s| s % 2 == 1),
    ])
    .walk(&[0, 1, 2, 1])
    .check();
    assert_eq!(checker.assert_properties().unwrap().states(), 3);
}

#[test]
fn a_bounded_run_fails_each_assertion_that_lacks_a_discovery() {
    let checker = Endless
        .checker()
        .timeout(Duration::from_millis(30))
        .spawn_bfs()
        .join();
    assert!(matches!(
        checker.assert_properties(),
        Err(SweepError::Bounded { .. })
    ));
    assert!(matches!(
        checker.assert_no_discovery("counts up"),
        Err(SweepError::Bounded { .. })
    ));
    assert!(matches!(
        checker.assert_any_discovery("absent"),
        Err(SweepError::Bounded { .. })
    ));
    assert_eq!(
        checker.assert_any_discovery("two steps out").unwrap().len(),
        2
    );
}

#[test]
fn assert_any_discovery_tells_an_unknown_property_from_one_without_discovery() {
    let checker = arrows().check();
    let unknown = SweepError::UnknownProperty { property: "absent" };
    assert_eq!(checker.assert_any_discovery("absent"), Err(unknown));
    let missing = SweepError::NotDiscovered { property: "at 9" };
    assert_eq!(checker.assert_any_discovery("at 9"), Err(missing));
    assert_eq!(
        checker.assert_any_discovery("at 1").unwrap().into_states(),
        vec![0, 1]
    );
}

#[test]
fn assert_no_discovery_names_an_example_that_was_not_expected() {
    let checker = arrows().check();
    let error = checker.assert_no_discovery("at 1").unwrap_err();
    let example = DiscoveryClassification::Example;
    assert!(
        matches!(error, SweepError::Discovered { property: "at 1", classification, .. }
            if classification == example),
        "{error:?}"
    );
    assert_eq!(checker.assert_no_discovery("at 9"), Ok(()));
    let unknown = SweepError::UnknownProperty { property: "absent" };
    assert_eq!(checker.assert_no_discovery("absent"), Err(unknown));
}

#[test]
fn assert_discovery_accepts_a_discovery_other_than_the_one_found() {
    let checker = arrows().walk(&[0, 5, 1]).check();
    assert_eq!(checker.assert_discovery("at 1", &[5, 1]), Ok(()));
    assert_eq!(checker.assert_discovery("under 3", &[5]), Ok(()));
    assert_eq!(checker.assert_discovery("odd", &[4]), Ok(()));
}

#[test]
fn assert_discovery_refuses_actions_that_are_no_discovery() {
    let checker = arrows().check();
    for (name, actions) in [("at 1", &[4][..]), ("under 3", &[1]), ("odd", &[7])] {
        let error = checker.assert_discovery(name, actions).unwrap_err();
        assert!(
            matches!(&error, SweepError::InvalidDiscovery { property, .. } if *property == name),
            "{error:?}"
        );
    }
    let missing = SweepError::NotDiscovered { property: "at 9" };
    assert_eq!(checker.assert_discovery("at 9", &[1]), Err(missing));
}

#[test]
fn assert_discovery_says_why_a_path_is_no_eventually_counterexample() {
    let error = arrows().check().assert_discovery("odd", &[1]).unwrap_err();
    let SweepError::InvalidDiscovery { reason, found, .. } = error else {
        panic!("expected an invalid discovery, got {error:?}");
    };
    assert!(reason.contains("satisfies eventually property"), "{reason}");
    assert!(reason.contains("nonterminal"), "{reason}");
    assert_eq!(found, "[4]");
}

#[test]
fn a_terminal_path_through_an_odd_state_is_refused_for_that_reason_alone() {
    // 0, 1, 2 ends at a terminal state and passes 1, where "odd" holds.
    let error = arrows()
        .check()
        .assert_discovery("odd", &[1, 2])
        .unwrap_err();
    let SweepError::InvalidDiscovery { reason, .. } = error else {
        panic!("expected an invalid discovery, got {error:?}");
    };
    assert_eq!(
        reason,
        " (incorrect counterexample satisfies eventually property)"
    );
}

/// A count from 0 that may step up by one, within 2, or wait; every state offers both, and at
/// 2 neither leads to a next state within the boundary.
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
        vec![Property::eventually("at 5", |_, s| *s == 5)]
    }
}

#[test]
fn a_state_whose_next_states_lie_outside_the_boundary_is_terminal() {
    let checker = Capped.checker().spawn_bfs().join();
    let found = checker.assert_any_discovery("at 5").unwrap();
    assert_eq!(found.clone().into_states(), vec![0, 1, 2]);
    assert_eq!(
        checker.assert_discovery("at 5", &found.into_actions()),
        Ok(())
    );
    let error = checker.assert_discovery("at 5", &[Some(1)]).unwrap_err();
    let SweepError::InvalidDiscovery { reason, .. } = error else {
        panic!("expected an invalid discovery, got {error:?}");
    };
    assert!(reason.contains("nonterminal"), "{reason}");
}
