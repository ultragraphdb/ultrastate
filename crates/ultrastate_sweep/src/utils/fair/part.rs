// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The fair part of a strongly connected component.
//!
//! A component is fair when no weak class is enabled in each of its states
//! and taken by none of its steps, and no strong class is enabled in any
//! of its states and taken by none of its steps. A weak class that breaks
//! this breaks it for every part of the component too, since each part
//! enables it everywhere and takes no more. A strong class that breaks it
//! is enabled only in some states: those are removed, and the rest is
//! decomposed again.

use super::components::Components;
use super::graph::Graph;
use super::mask::{and_into, both_but, is_empty, meets, or_into};
use super::stopped::Stopped;
use crate::utils::watch::Watch;
use crate::Model;
use std::hash::Hash;

/// The classes a set of states enables and takes.
pub(super) struct Summary {
    /// Taken by a step between two states of the set.
    pub taken: Vec<u64>,
    /// Enabled in every state of the set.
    pub everywhere: Vec<u64>,
    /// Enabled in some state of the set.
    pub somewhere: Vec<u64>,
}

/// The classes `states` enable and take; `inside` marks exactly `states`.
pub(super) fn summarize(graph: &Graph, inside: &[bool], states: &[usize]) -> Summary {
    let mut summary = Summary {
        taken: vec![0; graph.words],
        everywhere: vec![u64::MAX; graph.words],
        somewhere: vec![0; graph.words],
    };
    for &state in states {
        and_into(&mut summary.everywhere, graph.enabled_in(state));
        or_into(&mut summary.somewhere, graph.enabled_in(state));
        for edge in graph.edges(state) {
            if inside[graph.targets[edge]] {
                or_into(&mut summary.taken, graph.taken_by(edge));
            }
        }
    }
    summary
}

/// A fair part of `component`, a strongly connected component of `graph`
/// with a step inside it, if one exists. `inside` is false for every
/// state, and is again on return.
pub(super) fn fair_part<M>(
    graph: &Graph,
    components: &mut Components,
    inside: &mut [bool],
    component: Vec<usize>,
    watch: &mut Watch<'_, M>,
) -> Result<Option<Vec<usize>>, Stopped>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let mut pending = vec![component];
    while let Some(part) = pending.pop() {
        for &state in &part {
            inside[state] = true;
        }
        let summary = summarize(graph, inside, &part);
        for &state in &part {
            inside[state] = false;
        }
        let weak = both_but(&graph.weak, &summary.everywhere, &summary.taken);
        if !is_empty(&weak) {
            continue;
        }
        let strong = both_but(&graph.strong, &summary.somewhere, &summary.taken);
        if is_empty(&strong) {
            return Ok(Some(part));
        }
        let rest: Vec<usize> = part
            .into_iter()
            .filter(|state| !meets(graph.enabled_in(*state), &strong))
            .collect();
        pending.extend(components.of(graph, &rest, watch)?);
    }
    Ok(None)
}
