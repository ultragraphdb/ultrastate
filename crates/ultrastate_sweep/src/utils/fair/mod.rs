// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// After stateright PRs #90 and #94 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The `eventually` properties of a model that declares fairness, checked
//! once the search has ended, on the graph of the states it generated.
//!
//! A fair counterexample to `eventually P` is a path from an initial state
//! through states where `P` does not hold that ends in a state where no
//! class is enabled, where the behavior stutters for ever as TLA+ allows,
//! or loops in a fair part of a strongly connected component of those
//! states ([`part`]). A class counts as enabled in a state when an action
//! of the class leads to any next state, not only to one inside the
//! component. A run with symmetry is not checked: the outcome refuses it
//! ([`SweepError::FairnessUnderSymmetry`](crate::SweepError::FairnessUnderSymmetry)).
//!
//! When no property has a fair counterexample and no bound ended the run,
//! the same search over every state tells whether any behavior is fair.

mod components;
mod graph;
mod lasso;
mod mask;
mod part;
mod reach;
mod verdict;

use crate::utils::shared::Shared;
use crate::utils::watch::Watch;
use crate::{Expectation, Model, Property};
use components::Components;
use graph::Graph;
use lasso::Lasso;
use mask::is_empty;
use std::hash::Hash;
use std::sync::atomic::Ordering;
pub(crate) use verdict::{ends_fairly, stutters};

/// A pass that stopped because the run was aborted or reached its time
/// bound.
pub(super) struct Stopped;

/// Checks the run's `eventually` properties under the model's fairness,
/// recording a fair counterexample to each that has one, and records
/// whether no behavior is fair. Does nothing more once stopped.
pub(crate) fn check<M>(shared: &Shared<M>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    if shared.settings.symmetry.is_some() {
        return;
    }
    let mut watch = Watch::new(shared);
    let properties: Vec<&Property<M>> = shared
        .properties
        .iter()
        .filter(|property| property.expectation() == Expectation::Eventually)
        .collect();
    let Ok(graph) = graph::build(shared, &properties, &mut watch) else {
        return;
    };
    let mut search = Search {
        graph: &graph,
        components: Components::new(graph.len()),
        inside: vec![false; graph.len()],
    };
    let mut fair = false;
    for (holds, property) in graph.holds.iter().zip(&properties) {
        match search.counterexample(Some(holds), &mut watch) {
            Ok(Some(lasso)) => {
                fair = true;
                shared.record(property, lasso::replay(shared, &graph, &lasso));
            }
            Ok(None) => {}
            Err(Stopped) => return,
        }
    }
    if fair || graph.len() == 0 || shared.bound().is_some() {
        return;
    }
    if let Ok(None) = search.counterexample(None, &mut watch) {
        shared.no_fair_behavior.store(true, Ordering::Relaxed);
    }
}

/// A search of one graph for fair counterexamples, with its working
/// memory.
struct Search<'a> {
    graph: &'a Graph,
    components: Components,
    /// False for every state between calls.
    inside: Vec<bool>,
}

impl Search<'_> {
    /// A fair behavior through states where `holds` is false, or through
    /// any state if `holds` is `None`: a path to the nearest state where no
    /// class is enabled, to stutter there for ever, else a loop in the
    /// first fair part, in order of distance from the initial states.
    fn counterexample<M>(
        &mut self,
        holds: Option<&[bool]>,
        watch: &mut Watch<'_, M>,
    ) -> Result<Option<Lasso>, Stopped>
    where
        M: Model,
        M::State: Hash + Clone,
        M::Action: Clone,
    {
        let graph = self.graph;
        let reach = reach::reach(graph, holds, watch)?;
        let stutter = reach
            .order
            .iter()
            .find(|&&state| is_empty(graph.enabled_in(state)));
        if let Some(&state) = stutter {
            let (init, edges) = reach.stem(state);
            return Ok(Some(Lasso {
                init,
                edges,
                loop_start: None,
            }));
        }
        let mut found = self.components.of(graph, &reach.order, watch)?;
        found.sort_by_key(|component| component.iter().map(|&s| reach.rank[s]).min());
        for component in found {
            let part = part::fair_part(
                graph,
                &mut self.components,
                &mut self.inside,
                component,
                watch,
            )?;
            let Some(part) = part else {
                continue;
            };
            let Some(&entry) = part.iter().min_by_key(|&&state| reach.rank[state]) else {
                continue;
            };
            let (init, mut edges) = reach.stem(entry);
            let loop_start = Some(edges.len());
            edges.extend(lasso::cycle(graph, &part, entry));
            return Ok(Some(Lasso {
                init,
                edges,
                loop_start,
            }));
        }
        Ok(None)
    }
}
