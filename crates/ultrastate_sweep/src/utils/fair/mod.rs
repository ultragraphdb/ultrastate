// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The `eventually` properties of a model that declares fairness, checked once the search has
//! ended, on the graph of the states it generated.
//!
//! A fair counterexample to `eventually P` runs from an initial state through states where `P`
//! does not hold, and either stops at a state that enables no class, to stutter there for ever
//! as TLA+ allows, or loops in a fair part of a strongly connected component of those states
//! ([`part`]). A run with symmetry is not checked: its outcome refuses it
//! ([`SweepError::FairnessUnderSymmetry`](crate::SweepError::FairnessUnderSymmetry)).
//!
//! Checking for cycles after the search follows stateright's pull requests #90 and #94
//! (<https://github.com/stateright/stateright>); this implementation is UltraState's own.

mod components;
mod graph;
mod lasso;
mod mask;
mod part;
mod reach;
mod stopped;
mod verdict;

use crate::utils::run::Run;
use crate::utils::watch::Watch;
use crate::{Expectation, Model, Property};
use components::Components;
use graph::Graph;
use lasso::Lasso;
use mask::is_empty;
use std::hash::Hash;
use stopped::Stopped;
pub(crate) use verdict::{ends_fairly, stutters};

/// Records a fair counterexample to each `eventually` property of `run` that has one. When
/// none has and no bound ended the run, notes whether any behaviour is fair at all.
pub(crate) fn check<M>(run: &Run<M>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    if run.uses_symmetry() {
        return;
    }
    let mut watch = Watch::new(run);
    let eventually: Vec<&Property<M>> = (run.properties.iter())
        .filter(|property| property.expectation() == Expectation::Eventually)
        .collect();
    let Ok(graph) = graph::build(run, &eventually, &mut watch) else {
        return;
    };
    let mut scratch = Scratch::new(graph.len());
    let mut any_fair = false;
    for (holds, property) in graph.holds.iter().zip(&eventually) {
        match fair_lasso(&graph, Some(holds), &mut scratch, &mut watch) {
            Ok(Some(found)) => {
                any_fair = true;
                run.record(property, lasso::replay(run, &graph, &found));
            }
            Ok(None) => {}
            Err(Stopped) => return,
        }
    }
    if any_fair || graph.len() == 0 || run.bound().is_some() {
        return;
    }
    if let Ok(None) = fair_lasso(&graph, None, &mut scratch, &mut watch) {
        run.note_no_fair_behavior();
    }
}

/// The working memory of the searches over one graph.
struct Scratch {
    components: Components,
    /// False for every state between searches.
    inside: Vec<bool>,
}

impl Scratch {
    fn new(states: usize) -> Self {
        Self {
            components: Components::new(states),
            inside: vec![false; states],
        }
    }
}

/// A fair behaviour through states where `holds` is false, or through any state when `holds`
/// is `None`. The nearest state that enables no class, to stutter at, comes first; then a loop
/// in the fair part of the component nearest the initial states, entered at its nearest state.
fn fair_lasso<M>(
    graph: &Graph,
    holds: Option<&[bool]>,
    scratch: &mut Scratch,
    watch: &mut Watch<'_, M>,
) -> Result<Option<Lasso>, Stopped>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    let reached = reach::reach(graph, holds, watch)?;
    let resting = (reached.order.iter()).find(|&&state| is_empty(graph.enabled_in(state)));
    if let Some(&state) = resting {
        let (init, edges) = reached.stem(state);
        return Ok(Some(Lasso {
            init,
            edges,
            loop_start: None,
        }));
    }
    let mut found = scratch.components.of(graph, &reached.order, watch)?;
    found.sort_by_key(|component| component.iter().map(|&state| reached.rank[state]).min());
    for component in found {
        let fair = part::fair_part(
            graph,
            &mut scratch.components,
            &mut scratch.inside,
            component,
            watch,
        )?;
        let entry = fair.as_ref().and_then(|part| {
            part.iter()
                .copied()
                .min_by_key(|&state| reached.rank[state])
        });
        if let (Some(part), Some(entry)) = (fair, entry) {
            let (init, mut edges) = reached.stem(entry);
            let loop_start = Some(edges.len());
            edges.extend(lasso::cycle(graph, &part, entry));
            return Ok(Some(Lasso {
                init,
                edges,
                loop_start,
            }));
        }
    }
    Ok(None)
}
