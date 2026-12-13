// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Whether a [`TinyGraph`] has a fair behavior that never reaches a
//! target, by enumerating its fair lassos rather than searching it.
//!
//! A lasso is a path from an initial state into a loop repeated for ever;
//! what fairness judges is the set of steps the loop repeats. Every such
//! set is a nonempty set of edges that is strongly connected: each edge's
//! end reaches each edge's start through edges of the set. Conversely,
//! a loop takes every edge of such a set once a lap. So the reference
//! enumerates every subset of the graph's edges, keeps the strongly
//! connected ones, and judges each by the classes its states enable and
//! its edges take. It uses no search order and no component algorithm.
//!
//! A behavior may also stop at a state for ever. With a fair action
//! declared it may stop, as a TLA+ behavior stutters, wherever no fair
//! action is enabled; with none declared, only where no action is.

use crate::utils_tests::tiny_graph::{TinyGraph, STATES};
use std::sync::OnceLock;

/// The bit of the edge from `from` to `to`.
fn edge(from: u8, to: u8) -> u16 {
    1 << (STATES * from + to)
}

/// The states an edge of `edges` starts or ends at.
fn states_of(edges: u16) -> u8 {
    let mut states = 0;
    for from in 0..STATES {
        for to in 0..STATES {
            if edges & edge(from, to) != 0 {
                states |= (1 << from) | (1 << to);
            }
        }
    }
    states
}

/// The states reachable from `from` in zero or more steps along `edges`.
fn reachable(edges: u16, from: u8) -> u8 {
    let mut seen = 1 << from;
    loop {
        let mut next = seen;
        for a in 0..STATES {
            for b in 0..STATES {
                if seen & (1 << a) != 0 && edges & edge(a, b) != 0 {
                    next |= 1 << b;
                }
            }
        }
        if next == seen {
            return seen;
        }
        seen = next;
    }
}

/// Whether `edges` is nonempty and strongly connected.
fn strongly_connected(edges: u16) -> bool {
    let states = states_of(edges);
    edges != 0
        && (0..STATES)
            .filter(|s| states & (1 << s) != 0)
            .all(|s| reachable(edges, s) & states == states)
}

/// For each set of edges, its strongly connected subsets.
fn loops_within(edges: u16) -> &'static [u16] {
    static TABLE: OnceLock<Vec<Vec<u16>>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        (0..1u16 << (STATES * STATES))
            .map(|all| {
                (1..=all)
                    .filter(|sub| sub & !all == 0 && strongly_connected(*sub))
                    .collect()
            })
            .collect()
    });
    &table[usize::from(edges)]
}

/// Whether a loop repeating exactly `loop_edges` is fair in `graph`: for
/// each fair action, the loop takes it (an edge into its state), or the
/// action is not enabled in some state of the loop (weak), or in none
/// (strong). An action is enabled where the graph has its edge.
pub fn fair_loop(graph: TinyGraph, loop_edges: u16) -> bool {
    let states = states_of(loop_edges);
    (0..STATES).all(|action| {
        let taken = (0..STATES).any(|from| loop_edges & edge(from, action) != 0);
        let enabled: Vec<bool> = (0..STATES)
            .filter(|s| states & (1 << s) != 0)
            .map(|s| graph.edges & edge(s, action) != 0)
            .collect();
        if taken {
            true
        } else if graph.strong & (1 << action) != 0 {
            !enabled.iter().any(|e| *e)
        } else if graph.weak & (1 << action) != 0 {
            !enabled.iter().all(|e| *e)
        } else {
            true
        }
    })
}

/// Whether a behavior of `graph` may stop at `state` for ever: with a fair
/// action declared, if `state` enables no fair action; else if it has no
/// successors.
pub fn may_stop(graph: TinyGraph, state: u8) -> bool {
    let fair = graph.weak | graph.strong;
    if fair == 0 {
        graph.successors(state).is_empty()
    } else {
        (0..STATES)
            .all(|action| fair & (1 << action) == 0 || graph.edges & edge(state, action) == 0)
    }
}

/// Whether `graph` has a fair behavior that passes no state of `avoid`:
/// a path from an initial state outside `avoid`, through states outside
/// it, to a state where a behavior may stop ([`may_stop`]), or into a fair
/// loop.
pub fn has_fair_behavior_avoiding(graph: TinyGraph, avoid: u8) -> bool {
    let open = !avoid & ((1 << STATES) - 1);
    let mut inner = 0u16;
    for from in 0..STATES {
        for to in 0..STATES {
            if open & (1 << from) != 0 && open & (1 << to) != 0 {
                inner |= edge(from, to);
            }
        }
    }
    let inner = graph.edges & inner;
    let starts = graph.inits & open;
    let reached = (0..STATES)
        .filter(|s| starts & (1 << s) != 0)
        .fold(0u8, |acc, s| acc | reachable(inner, s));
    let stops = (0..STATES).any(|s| reached & (1 << s) != 0 && may_stop(graph, s));
    stops
        || loops_within(inner)
            .iter()
            .any(|l| states_of(*l) & !reached == 0 && fair_loop(graph, *l))
}

/// Whether "target" holds under `graph`'s fairness: no fair behavior
/// avoids the targets.
pub fn fair_eventually_holds(graph: TinyGraph) -> bool {
    !has_fair_behavior_avoiding(graph, graph.targets)
}

/// Whether `graph` has a fair behavior at all.
pub fn has_fair_behavior(graph: TinyGraph) -> bool {
    has_fair_behavior_avoiding(graph, 0)
}
