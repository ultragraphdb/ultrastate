// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `eventually` under fairness: a livelock ruled out by weak or by strong
//! fairness, contradictory fairness reported as no fair behavior, and the
//! fairness of a counterexample asserted.

use crate::utils_tests::livelock::{Act, Livelock, DONE, TRYING, WAITING};
use ultrastate_sweep::{Fairness, Model, Property, Strength, SweepError};

#[test]
fn a_livelock_under_weak_fairness_is_not_reported() {
    let model = Livelock {
        finish: Some(Strength::Weak),
        wait: false,
    };
    for checker in [
        model.checker().spawn_bfs().join(),
        model.checker().spawn_dfs().join(),
        model.checker().threads(4).spawn_bfs().join(),
    ] {
        assert_eq!(checker.assert_properties().unwrap().states(), 2);
    }
}

#[test]
fn a_livelock_without_fairness_is_reported() {
    let model = Livelock {
        finish: None,
        wait: false,
    };
    let found = model
        .checker()
        .spawn_bfs()
        .join()
        .discovery("done")
        .unwrap();
    assert_eq!(found.loop_start(), Some(0));
    assert_eq!(found.into_states(), vec![TRYING, TRYING]);
}

#[test]
fn weak_fairness_allows_a_loop_that_passes_a_state_where_the_action_is_not_enabled() {
    let model = Livelock {
        finish: Some(Strength::Weak),
        wait: true,
    };
    for checker in [
        model.checker().spawn_bfs().join(),
        model.checker().spawn_dfs().join(),
    ] {
        let found = checker.discovery("done").unwrap();
        let loop_start = found.loop_start().unwrap();
        let states = found.clone().into_states();
        assert_eq!(states.first(), Some(&TRYING));
        // The loop passes waiting, where `Finish` is not enabled.
        assert!(states[loop_start..].contains(&WAITING), "{states:?}");
        checker
            .assert_discovery("done", &found.into_actions())
            .unwrap();
        assert_eq!(checker.outcome().unwrap().states(), 3);
    }
}

#[test]
fn strong_fairness_rules_out_a_loop_that_enables_the_action_in_one_state() {
    let model = Livelock {
        finish: Some(Strength::Strong),
        wait: true,
    };
    for checker in [
        model.checker().spawn_bfs().join(),
        model.checker().spawn_dfs().join(),
        model.checker().threads(3).spawn_bfs().join(),
    ] {
        assert_eq!(checker.assert_properties().unwrap().states(), 3);
    }
}

#[test]
fn assert_discovery_rejects_an_unfair_loop() {
    let model = Livelock {
        finish: Some(Strength::Weak),
        wait: true,
    };
    let checker = model.checker().spawn_bfs().join();
    let error = checker.assert_discovery("done", &[Act::Spin]).unwrap_err();
    let SweepError::InvalidDiscovery { reason, .. } = error else {
        panic!("{error:?}");
    };
    assert!(reason.contains("unfair"), "{reason}");
    checker
        .assert_discovery("done", &[Act::Wait, Act::Resume])
        .unwrap();
    checker
        .assert_discovery("done", &[Act::Spin, Act::Wait, Act::Resume])
        .unwrap();
}

/// A state that may spin for ever, or go to 9, outside the boundary; `go`
/// is the fairness of the step to 9, and `spin` whether spinning is
/// possible. The action 7 has no next state.
struct Stuck {
    go: Option<Strength>,
    spin: bool,
}

impl Model for Stuck {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        vec![0]
    }

    fn actions(&self, _: &u8, actions: &mut Vec<u8>) {
        if self.spin {
            actions.push(0);
        }
        actions.extend([7, 9]);
    }

    fn next_state(&self, _: &u8, action: u8) -> Option<u8> {
        (action != 7).then_some(action)
    }

    fn within_boundary(&self, state: &u8) -> bool {
        *state < 5
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        self.go
            .map(|strength| Fairness::new(strength, "go", 0, |_, _, a| *a == 9))
            .into_iter()
            .collect()
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("gone", |_, s| *s == 9)]
    }
}

#[test]
fn contradictory_fairness_is_reported_as_no_fair_behavior() {
    // The only infinite execution spins at 0 while the step to 9 stays
    // enabled and untaken.
    for strength in [Strength::Weak, Strength::Strong] {
        let model = || Stuck {
            go: Some(strength),
            spin: true,
        };
        for checker in [
            model().checker().spawn_bfs().join(),
            model().checker().spawn_dfs().join(),
        ] {
            assert_eq!(checker.discovery("gone"), None);
            let receipt = checker.receipt();
            assert_eq!(
                checker.outcome(),
                Err(SweepError::NoFairBehavior { receipt })
            );
            assert_eq!(
                checker.assert_properties(),
                Err(SweepError::NoFairBehavior { receipt })
            );
        }
    }
}

#[test]
fn without_fairness_the_same_loop_is_a_counterexample() {
    let checker = Stuck {
        go: None,
        spin: true,
    }
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(checker.discovery("gone").unwrap().loop_start(), Some(0));
    assert_eq!(checker.outcome().unwrap().states(), 1);
}

#[test]
fn a_terminal_state_that_enables_a_fair_class_is_no_fair_behavior() {
    // 0's only next state lies outside the boundary, so 0 is terminal, but
    // the step to it stays enabled.
    let checker = Stuck {
        go: Some(Strength::Weak),
        spin: false,
    }
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(checker.discovery("gone"), None);
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::NoFairBehavior { .. })
    ));
    let unfair = Stuck {
        go: None,
        spin: false,
    }
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(unfair.discovery("gone").unwrap().into_states(), vec![0]);
}

#[test]
fn a_terminal_state_where_no_class_is_enabled_is_a_fair_counterexample() {
    // Done is terminal; "done" never holds as "never".
    let model = Livelock {
        finish: Some(Strength::Weak),
        wait: false,
    };
    let checker = model.checker().spawn_bfs().join();
    assert_eq!(checker.discovery("done"), None);
    let never = NeverDone(model).checker().spawn_bfs().join();
    let found = never.discovery("never").unwrap();
    assert_eq!(found.loop_start(), None);
    assert_eq!(found.clone().into_states(), vec![TRYING, DONE]);
    never
        .assert_discovery("never", &found.into_actions())
        .unwrap();
    let error = never.assert_discovery("never", &[Act::Spin]).unwrap_err();
    assert!(matches!(error, SweepError::InvalidDiscovery { .. }));
}

/// [`Livelock`] with a property that never holds.
struct NeverDone(Livelock);

impl Model for NeverDone {
    type State = u8;
    type Action = Act;

    fn init_states(&self) -> Vec<u8> {
        self.0.init_states()
    }

    fn actions(&self, state: &u8, actions: &mut Vec<Act>) {
        self.0.actions(state, actions);
    }

    fn next_state(&self, state: &u8, action: Act) -> Option<u8> {
        self.0.next_state(state, action)
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        let strength = self.0.finish.unwrap_or(Strength::Weak);
        let mut classes = vec![Fairness::new(strength, "finish", 0, |_, _, a| {
            *a == Act::Finish
        })];
        if self.0.wait {
            classes.push(Fairness::weak("resume", 1, |_, _, a| *a == Act::Resume));
        }
        classes
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::eventually("never", |_, _| false),
            Property::always("small", |_, s| *s <= DONE),
            Property::eventually("done", |_, s| *s == DONE),
        ]
    }
}

#[test]
fn each_eventually_property_is_checked_under_fairness() {
    // Under weak fairness of `Finish`, spinning is ruled out but the loop
    // through waiting is not.
    let checker = |wait| {
        NeverDone(Livelock { finish: None, wait })
            .checker()
            .spawn_bfs()
            .join()
    };
    let straight = checker(false);
    assert!(straight.discovery("never").is_some());
    assert_eq!(straight.discovery("small"), None);
    assert_eq!(straight.discovery("done"), None);
    assert_eq!(straight.outcome().unwrap().states(), 2);
    let waiting = checker(true);
    assert!(waiting.discovery("never").is_some());
    let found = waiting.discovery("done").unwrap();
    assert_eq!(found.into_states(), vec![TRYING, WAITING, TRYING]);
}

#[test]
fn assert_discovery_rejects_a_loop_unfair_to_a_strong_class() {
    let checker = NeverDone(Livelock {
        finish: Some(Strength::Strong),
        wait: true,
    })
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(checker.discovery("done"), None);
    checker.assert_discovery("never", &[Act::Finish]).unwrap();
    let error = checker
        .assert_discovery("never", &[Act::Wait, Act::Resume])
        .unwrap_err();
    assert!(matches!(error, SweepError::InvalidDiscovery { .. }));
}

/// From 0, two unfair steps: to 1, which offers only a weakly fair step to
/// 9, outside the boundary; and to 3, which offers nothing.
struct TwoEnds;

impl Model for TwoEnds {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        vec![0]
    }

    fn actions(&self, state: &u8, actions: &mut Vec<u8>) {
        match *state {
            0 => actions.extend([1, 3]),
            1 => actions.push(9),
            _ => {}
        }
    }

    fn next_state(&self, _: &u8, action: u8) -> Option<u8> {
        Some(action)
    }

    fn within_boundary(&self, state: &u8) -> bool {
        *state < 5
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        vec![Fairness::weak("go", 0, |_, _, action| *action == 9)]
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("never", |_, _| false)]
    }
}

#[test]
fn a_terminal_state_that_enables_a_fair_class_is_no_fair_counterexample() {
    // 0 and 3 enable no class, so a behavior may stutter at either; 1 is
    // terminal within the boundary but enables the fair step out of it.
    let checker = TwoEnds.checker().spawn_bfs().join();
    assert_eq!(checker.discovery("never").unwrap().into_states(), vec![0]);
    checker.assert_discovery("never", &[]).unwrap();
    checker.assert_discovery("never", &[3]).unwrap();
    let refused = checker.assert_discovery("never", &[1]);
    assert!(
        matches!(refused, Err(SweepError::InvalidDiscovery { .. })),
        "{refused:?}"
    );
}

/// From 0, an unfair step to the goal, 1; a weak class over an action the
/// model never offers.
struct Stutter;

impl Model for Stutter {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        vec![0]
    }

    fn actions(&self, state: &u8, actions: &mut Vec<u8>) {
        if *state == 0 {
            actions.push(1);
        }
    }

    fn next_state(&self, _: &u8, action: u8) -> Option<u8> {
        Some(action)
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        vec![Fairness::weak("absent", 0, |_, _, action| *action == 7)]
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("goal", |_, s| *s == 1)]
    }
}

#[test]
fn a_behavior_may_stutter_for_ever_where_no_fair_class_is_enabled() {
    // As TLA+'s Init /\ [][Next]_v /\ WF_v(A): the unfair step to the goal
    // need never be taken, so the behavior may stay at 0.
    for checker in [
        Stutter.checker().spawn_bfs().join(),
        Stutter.checker().spawn_dfs().join(),
    ] {
        let found = checker.discovery("goal").unwrap();
        assert_eq!(found.loop_start(), None);
        assert_eq!(found.into_states(), vec![0]);
        checker.assert_discovery("goal", &[]).unwrap();
    }
}
