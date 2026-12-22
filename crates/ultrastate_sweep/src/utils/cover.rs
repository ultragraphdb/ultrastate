// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The covering search: the states kept, those left to expand, and the properties violated.

use crate::utils::trail::Trail;
use crate::{Bound, Covering, CoveringReport, Path, Property, Receipt, SweepError};
use ahash::RandomState;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// A state kept, with the number of its visit, which tells it from a later state in its place.
struct Kept<State> {
    state: State,
    visit: usize,
}

/// A state to expand: its place, the number of its visit, the path to it and its depth.
struct Next {
    place: usize,
    visit: usize,
    trail: Trail,
    depth: usize,
}

/// A search of `model` under way.
pub(crate) struct Cover<'m, M: Covering> {
    model: &'m M,
    max_states: Option<usize>,
    timeout: Option<Duration>,
    start: Instant,
    /// The states kept, each at a place; a place without one is in `free`.
    places: Vec<Option<Kept<M::State>>>,
    free: Vec<usize>,
    /// The places of the states kept, by control.
    controls: HashMap<M::Control, Vec<usize>, RandomState>,
    /// The states to expand, by rank.
    frontier: Vec<Vec<Next>>,
    /// The properties no state visited violates.
    open: Vec<Property<M>>,
    violated: Vec<(&'static str, Trail)>,
    visited: usize,
    expanded: usize,
    events: usize,
    steps: usize,
    depth: usize,
}

impl<'m, M: Covering> Cover<'m, M>
where
    M::State: Clone,
    M::Action: Clone,
{
    /// A search of `model` for violations of `properties`, within the bounds given.
    pub(crate) fn new(
        model: &'m M,
        properties: Vec<Property<M>>,
        max_states: Option<usize>,
        timeout: Option<Duration>,
    ) -> Self {
        Self {
            model,
            max_states,
            timeout,
            start: Instant::now(),
            places: Vec::new(),
            free: Vec::new(),
            controls: HashMap::with_hasher(RandomState::with_seeds(1, 2, 3, 4)),
            frontier: Vec::new(),
            open: properties,
            violated: Vec::new(),
            visited: 0,
            expanded: 0,
            events: 0,
            steps: 0,
            depth: 0,
        }
    }

    /// Runs to the end; the properties `preserved` names are reported as covered.
    pub(crate) fn run(
        mut self,
        preserved: &[&'static str],
    ) -> Result<CoveringReport<M::State, M::Action>, SweepError> {
        for (index, state) in self.model.init_states().into_iter().enumerate() {
            if self.model.within_boundary(&state) {
                self.reach(state, 0, || Trail::root(index))?;
            }
        }
        let mut actions = Vec::new();
        while let Some(next) = self.next() {
            // A state covered since it was visited left its place, perhaps to another.
            let Some(state) = self.kept_since(&next) else {
                continue;
            };
            if let Some(timeout) = self.timeout {
                if self.start.elapsed() >= timeout {
                    return Err(self.bounded(Bound::Time(timeout)));
                }
            }
            self.expand(&next, &state, &mut actions)?;
        }
        self.report(preserved)
    }

    /// The state to expand next: of those of the largest rank, the one visited last.
    fn next(&mut self) -> Option<Next> {
        while let Some(largest) = self.frontier.last_mut() {
            if let Some(next) = largest.pop() {
                return Some(next);
            }
            drop(self.frontier.pop());
        }
        None
    }

    /// The state of `next`, if it is still kept.
    fn kept_since(&self, next: &Next) -> Option<M::State> {
        let kept = self.places.get(next.place)?.as_ref()?;
        (kept.visit == next.visit).then(|| kept.state.clone())
    }

    /// Takes each action that `state` offers.
    fn expand(
        &mut self,
        next: &Next,
        state: &M::State,
        actions: &mut Vec<M::Action>,
    ) -> Result<(), SweepError> {
        self.expanded += 1;
        self.model.actions(state, actions);
        for (index, action) in actions.drain(..).enumerate() {
            self.events += 1;
            let reached = (self.model.next_state(state, action))
                .filter(|reached| self.model.within_boundary(reached));
            if let Some(reached) = reached {
                self.steps += 1;
                self.reach(reached, next.depth + 1, || next.trail.child(index))?;
            }
        }
        Ok(())
    }

    /// Keeps `state` unless a kept state covers it, and drops the kept states it covers. `trail`
    /// gives the path to it.
    fn reach(
        &mut self,
        state: M::State,
        depth: usize,
        trail: impl FnOnce() -> Trail,
    ) -> Result<(), SweepError> {
        let (model, places) = (self.model, &mut self.places);
        let same = self.controls.entry(model.control(&state)).or_default();
        let state_at = |place: usize| places.get(place).and_then(Option::as_ref);
        if (same.iter()).any(|&at| state_at(at).is_some_and(|k| model.covers(&k.state, &state))) {
            return Ok(());
        }
        if let Some(most) = self.max_states.filter(|&most| self.visited >= most) {
            return Err(self.bounded(Bound::States(most)));
        }
        let emptied = &mut self.free;
        same.retain(|&at| {
            let place = places.get_mut(at);
            let dropped = place.and_then(|p| p.take_if(|k| model.covers(&state, &k.state)));
            if dropped.is_some() {
                emptied.push(at);
            }
            dropped.is_none()
        });
        let trail = trail();
        self.open.retain(|property| {
            let holds = property.holds(model, &state);
            if !holds {
                self.violated.push((property.name(), trail.clone()));
            }
            holds
        });
        let rank = model.rank(&state);
        let visit = self.visited;
        self.visited += 1;
        self.depth = self.depth.max(depth);
        let kept = Some(Kept { state, visit });
        let place = self.free.pop().unwrap_or(places.len());
        match places.get_mut(place) {
            Some(empty) => *empty = kept,
            None => places.push(kept),
        }
        same.push(place);
        if self.frontier.len() <= rank {
            self.frontier.resize_with(rank + 1, Vec::new);
        }
        if let Some(equal) = self.frontier.get_mut(rank) {
            equal.push(Next {
                place,
                visit,
                trail,
                depth,
            });
        }
        Ok(())
    }

    /// The counts so far.
    fn receipt(&self) -> Receipt {
        let elapsed = self.start.elapsed();
        Receipt::new(self.visited, self.events, self.steps, self.depth, elapsed)
    }

    /// The error of a search that `bound` ended.
    fn bounded(&self, bound: Bound) -> SweepError {
        SweepError::Bounded {
            bound,
            receipt: self.receipt(),
        }
    }

    /// The report of the search at its end.
    fn report(
        self,
        preserved: &[&'static str],
    ) -> Result<CoveringReport<M::State, M::Action>, SweepError> {
        let receipt = self.receipt();
        let names = self.open.iter().map(Property::name);
        let unviolated = names.partition(|name| preserved.contains(name));
        let violations = (self.violated.iter())
            .map(|(name, trail)| {
                let path = Path::from_action_indices(self.model, &trail.indices())?;
                Ok((*name, path))
            })
            .collect::<Result<_, SweepError>>()?;
        let kept = self.places.into_iter().flatten().map(|kept| kept.state);
        let kept = kept.collect();
        Ok(CoveringReport::new(
            kept,
            receipt,
            self.expanded,
            unviolated,
            violations,
        ))
    }
}
