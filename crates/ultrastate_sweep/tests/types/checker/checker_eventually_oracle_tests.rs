// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `eventually` on every directed graph of three states (512), every
//! nonempty set of initial states (7) and every set of targets (8): 28,672
//! cases, each compared with the answer computed without a search.

use crate::utils_tests::tiny_graph::{TinyGraph, STATES};
use ultrastate_sweep::{Checker, Model};

/// Every case.
fn cases() -> impl Iterator<Item = TinyGraph> {
    (0..1u16 << (STATES * STATES)).flat_map(|edges| {
        (1..1u8 << STATES).flat_map(move |inits| {
            (0..1u8 << STATES).map(move |targets| TinyGraph {
                edges,
                inits,
                targets,
                weak: 0,
                strong: 0,
            })
        })
    })
}

/// Whether some path from an initial state ends, without passing a target,
/// at a state with no successors.
fn has_finite_counterexample(graph: TinyGraph) -> bool {
    let mut seen = 0u8;
    let mut stack: Vec<u8> = graph
        .init_states()
        .into_iter()
        .filter(|s| !graph.is_target(*s))
        .collect();
    while let Some(state) = stack.pop() {
        if seen & (1 << state) != 0 {
            continue;
        }
        seen |= 1 << state;
        let successors = graph.successors(state);
        if successors.is_empty() {
            return true;
        }
        stack.extend(successors.into_iter().filter(|s| !graph.is_target(*s)));
    }
    false
}

/// Why `checker`'s discovery is not a counterexample to "target" in
/// `graph`, if it is not one: a path from an initial state, through no
/// target, to a state with no successors or, at its loop start, back to a
/// state of the path.
fn invalid(graph: TinyGraph, checker: &Checker<TinyGraph>) -> Option<String> {
    let found = checker.discovery("target")?;
    let loop_start = found.loop_start();
    let states = found.into_states();
    let first = *states.first()?;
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
    let last = *states.last()?;
    match loop_start {
        Some(at) if at + 1 >= states.len() || states[at] != last => {
            Some(format!("{states:?} does not return to its state {at}"))
        }
        Some(_) => None,
        None if !graph.successors(last).is_empty() => {
            Some(format!("{states:?} ends where a step is possible"))
        }
        None => None,
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Tally {
    violations: usize,
    found: usize,
    /// Violations with no finite counterexample, found as a loop.
    loops_only: usize,
    missed_finite: usize,
    missed_infinite: usize,
    false_alarms: usize,
}

fn tally(check: fn(TinyGraph) -> Checker<TinyGraph>) -> Tally {
    let mut tally = Tally::default();
    for graph in cases() {
        let checker = check(graph);
        let violated = !graph.eventually_holds();
        let discovery = checker.discovery("target");
        let found = discovery.is_some();
        if let Some(why) = invalid(graph, &checker) {
            panic!("{graph:?}: {why}");
        }
        if let Some(path) = &discovery {
            let actions = path.clone().into_actions();
            if let Err(error) = checker.assert_discovery("target", &actions) {
                panic!("{graph:?}: {error:?}");
            }
        }
        let finite = has_finite_counterexample(graph);
        if let Some(path) = discovery.filter(|_| violated && !finite) {
            assert!(
                path.loop_start().is_some(),
                "{graph:?}: no loop in {path:?}"
            );
            tally.loops_only += 1;
        }
        match (violated, found) {
            (true, true) => tally.found += 1,
            (true, false) if finite => tally.missed_finite += 1,
            (true, false) => tally.missed_infinite += 1,
            (false, true) => tally.false_alarms += 1,
            (false, false) => {}
        }
        if violated {
            tally.violations += 1;
        }
    }
    tally
}

#[test]
fn the_cases_hold_15440_violations() {
    let violations = cases().filter(|graph| !graph.eventually_holds()).count();
    assert_eq!(cases().count(), 28_672);
    assert_eq!(violations, 15_440);
}

/// Every violation found, among them as a loop each of the 11,725 that have
/// no finite counterexample, and no false alarm.
fn assert_complete(tally: &Tally) {
    let expected = Tally {
        violations: 15_440,
        found: 15_440,
        loops_only: 11_725,
        missed_finite: 0,
        missed_infinite: 0,
        false_alarms: 0,
    };
    assert_eq!(tally, &expected);
}

#[test]
fn bfs_finds_every_counterexample() {
    assert_complete(&tally(|graph| graph.checker().spawn_bfs().join()));
}

#[test]
fn dfs_finds_every_counterexample() {
    assert_complete(&tally(|graph| graph.checker().spawn_dfs().join()));
}

#[test]
fn several_threads_find_every_counterexample() {
    assert_complete(&tally(|graph| {
        graph.checker().threads(3).spawn_bfs().join()
    }));
}
