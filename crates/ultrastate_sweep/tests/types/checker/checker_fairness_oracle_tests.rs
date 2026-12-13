// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `eventually` under fairness on every directed graph of three states
//! (512), every nonempty set of initial states (7), every set of targets
//! (8) and every assignment of no, weak or strong fairness to each of the
//! three actions (27): 774,144 cases, each compared with a reference that
//! enumerates the fair lassos (`fair_lassos`).
//!
//! The cases take about 100 s in a debug build, so the tests run only in
//! release builds: `cargo test --release -p ultrastate_sweep
//! checker_fairness_oracle`, which CI runs.

use crate::utils_tests::fair_lassos::{
    fair_eventually_holds, fair_loop, has_fair_behavior, may_stop,
};
use crate::utils_tests::tiny_graph::{TinyGraph, STATES};
use ultrastate_sweep::{Checker, Model, SweepError};

/// Every case whose fairness assignment gives action 0 the fairness
/// `first`: 0 none, 1 weak, 2 strong.
fn cases(first: u8) -> impl Iterator<Item = TinyGraph> {
    (0..9u8).flat_map(move |rest| {
        let digits = [first, rest % 3, rest / 3];
        let mask = |level: u8| {
            (0..STATES).fold(0u8, |acc, s| {
                acc | (u8::from(digits[usize::from(s)] == level) << s)
            })
        };
        let (weak, strong) = (mask(1), mask(2));
        (0..1u16 << (STATES * STATES)).flat_map(move |edges| {
            (1..1u8 << STATES).flat_map(move |inits| {
                (0..1u8 << STATES).map(move |targets| TinyGraph {
                    edges,
                    inits,
                    targets,
                    weak,
                    strong,
                })
            })
        })
    })
}

/// The edge bits of the steps from `states[at]` to the end.
fn loop_edges(states: &[u8], at: usize) -> u16 {
    states[at..]
        .windows(2)
        .fold(0, |acc, pair| acc | (1 << (STATES * pair[0] + pair[1])))
}

/// Why `checker`'s discovery is not a fair counterexample to "target" in
/// `graph`, if it is not one.
fn invalid(graph: TinyGraph, checker: &Checker<TinyGraph>) -> Option<String> {
    let found = checker.discovery("target")?;
    let loop_start = found.loop_start();
    let states = found.into_states();
    let first = *states.first()?;
    let last = *states.last()?;
    if graph.inits & (1 << first) == 0 {
        return Some(format!("{states:?} starts at no initial state"));
    }
    if states.iter().any(|s| graph.is_target(*s)) {
        return Some(format!("{states:?} passes a target"));
    }
    if states
        .windows(2)
        .any(|pair| !graph.successors(pair[0]).contains(&pair[1]))
    {
        return Some(format!("{states:?} takes a missing edge"));
    }
    match loop_start {
        Some(at) if at + 1 >= states.len() || states[at] != last => {
            Some(format!("{states:?} does not return to its state {at}"))
        }
        Some(at) if !fair_loop(graph, loop_edges(&states, at)) => {
            Some(format!("{states:?} loops unfairly from {at}"))
        }
        Some(_) => None,
        None if !may_stop(graph, last) => Some(format!(
            "{states:?} ends where it may not stop: a fair step is enabled, or with no class declared, any step"
        )),
        None => None,
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Tally {
    cases: usize,
    violations: usize,
    found: usize,
    missed: usize,
    false_alarms: usize,
    no_fair_behavior: usize,
}

fn tally(first: u8, check: fn(TinyGraph) -> Checker<TinyGraph>) -> Tally {
    let mut tally = Tally::default();
    for graph in cases(first) {
        let checker = check(graph);
        let violated = !fair_eventually_holds(graph);
        if let Some(why) = invalid(graph, &checker) {
            panic!("{graph:?}: {why}");
        }
        let discovery = checker.discovery("target");
        if let Some(path) = &discovery {
            let actions = path.clone().into_actions();
            if let Err(error) = checker.assert_discovery("target", &actions) {
                panic!("{graph:?}: {error:?}");
            }
        }
        if matches!(checker.outcome(), Err(SweepError::NoFairBehavior { .. })) {
            assert!(!has_fair_behavior(graph), "{graph:?}");
            tally.no_fair_behavior += 1;
        }
        match (violated, discovery.is_some()) {
            (true, true) => tally.found += 1,
            (true, false) => tally.missed += 1,
            (false, true) => tally.false_alarms += 1,
            (false, false) => {}
        }
        tally.cases += 1;
        tally.violations += usize::from(violated);
    }
    tally
}

/// The violations the reference counts among the cases whose action 0 has
/// the fairness `first`: 344,400 in all.
const VIOLATIONS: [usize; 3] = [130_384, 108_160, 105_856];

fn assert_complete(first: u8, check: fn(TinyGraph) -> Checker<TinyGraph>) {
    let violations = VIOLATIONS[usize::from(first)];
    let expected = Tally {
        cases: 258_048,
        violations,
        found: violations,
        missed: 0,
        false_alarms: 0,
        no_fair_behavior: 0,
    };
    assert_eq!(tally(first, check), expected);
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn without_fairness_the_reference_is_the_least_fixed_point() {
    for graph in cases(0).filter(|g| g.weak == 0 && g.strong == 0) {
        assert_eq!(
            fair_eventually_holds(graph),
            graph.eventually_holds(),
            "{graph:?}"
        );
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn every_graph_has_a_fair_behavior() {
    // Each graph is explored whole, so a component no step leaves is fair
    // or a state with no successors is reached.
    for first in 0..3 {
        assert!(cases(first).all(has_fair_behavior));
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn bfs_matches_the_reference_with_action_0_unfair() {
    assert_complete(0, |graph| graph.checker().spawn_bfs().join());
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn bfs_matches_the_reference_with_action_0_weak() {
    assert_complete(1, |graph| graph.checker().spawn_bfs().join());
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn bfs_matches_the_reference_with_action_0_strong() {
    assert_complete(2, |graph| graph.checker().spawn_bfs().join());
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn dfs_matches_the_reference_with_action_0_unfair() {
    assert_complete(0, |graph| graph.checker().spawn_dfs().join());
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn dfs_matches_the_reference_with_action_0_weak() {
    assert_complete(1, |graph| graph.checker().spawn_dfs().join());
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn dfs_matches_the_reference_with_action_0_strong() {
    assert_complete(2, |graph| graph.checker().spawn_dfs().join());
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn three_threads_match_the_reference_with_action_0_unfair() {
    assert_complete(0, |graph| graph.checker().threads(3).spawn_bfs().join());
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn three_threads_match_the_reference_with_action_0_weak() {
    assert_complete(1, |graph| graph.checker().threads(3).spawn_bfs().join());
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_sweep checker_fairness_oracle"
)]
fn three_threads_match_the_reference_with_action_0_strong() {
    assert_complete(2, |graph| graph.checker().threads(3).spawn_bfs().join());
}
