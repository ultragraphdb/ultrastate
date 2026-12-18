// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a run's threads share: the model, what was generated and found, the counts and the
//! pool of work.

mod run_found;
mod run_result;

use crate::utils::end::End;
use crate::utils::entry::Entry;
use crate::utils::fingerprint::{fingerprint, KeySet};
use crate::utils::order::Order;
use crate::utils::plan::Plan;
use crate::utils::pool::Pool;
use crate::utils::trail::Trail;
use crate::{Fairness, Model, Path, Property, SweepError};
use std::hash::Hash;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// The state of one run.
pub(crate) struct Run<M: Model> {
    pub(crate) model: M,
    pub(crate) properties: Vec<Property<M>>,
    pub(crate) fairness: Vec<Fairness<M>>,
    pub(crate) plan: Plan<M::State>,
    pub(crate) started: Instant,
    pub(crate) pool: Pool<Entry<M::State>>,
    /// The keys of the states generated.
    generated: KeySet,
    /// The keys of next states of states at the depth bound that were not generated when those
    /// states were visited.
    cut: KeySet,
    /// For each property, the index of its slot in `found`: that of the first property of its
    /// name.
    slot_of: Vec<usize>,
    /// The first discovery of each property name.
    found: Vec<OnceLock<Path<M::State, M::Action>>>,
    pub(crate) visited: AtomicUsize,
    pub(crate) events: AtomicUsize,
    pub(crate) steps: AtomicUsize,
    pub(crate) depth: AtomicUsize,
    error: Mutex<Option<SweepError>>,
    /// Set when the fairness check of a run that no bound ended finds no fair behaviour.
    no_fair_behavior: AtomicBool,
}

impl<M> Run<M>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    /// A run of `model` under `plan`. Its first batch holds each initial state within the
    /// boundary whose key is new, in the order a thread visits them: breadth first, the first
    /// initial state first; depth first, the last.
    pub(crate) fn new(model: M, plan: Plan<M::State>) -> Self {
        let properties = model.properties();
        let fairness = model.fairness();
        let generated = KeySet::default();
        let mut first = Vec::new();
        for (index, state) in model.init_states().into_iter().enumerate() {
            if model.within_boundary(&state) && generated.insert(key(&plan, &state)) {
                first.push(Entry {
                    state,
                    trail: Trail::root(index),
                    depth: 0,
                });
            }
        }
        if plan.order == Order::Breadth {
            first.reverse();
        }
        let slot_of: Vec<usize> = (properties.iter())
            .map(|p| {
                properties
                    .iter()
                    .position(|q| q.name() == p.name())
                    .unwrap_or(0)
            })
            .collect();
        Self {
            model,
            found: properties.iter().map(|_| OnceLock::new()).collect(),
            slot_of,
            properties,
            fairness,
            pool: Pool::new(plan.threads, first),
            plan,
            started: Instant::now(),
            generated,
            cut: KeySet::default(),
            visited: AtomicUsize::new(0),
            events: AtomicUsize::new(0),
            steps: AtomicUsize::new(0),
            depth: AtomicUsize::new(0),
            error: Mutex::new(None),
            no_fair_behavior: AtomicBool::new(false),
        }
    }

    /// The key under which `state` is generated.
    pub(crate) fn key(&self, state: &M::State) -> u64 {
        key(&self.plan, state)
    }

    /// Notes `state` as generated; whether it was not before.
    pub(crate) fn generate(&self, state: &M::State) -> bool {
        self.generated.insert(self.key(state))
    }

    /// Whether a state of key `key` was generated.
    pub(crate) fn is_generated(&self, key: u64) -> bool {
        self.generated.contains(&key)
    }

    /// Notes that a next state of key `key` was cut off at the depth bound, unless it was
    /// generated.
    pub(crate) fn cut_off(&self, key: u64) {
        if !self.generated.contains(&key) {
            let _: bool = self.cut.insert(key);
        }
    }

    /// Counts a visit, unless the bound of states is reached; then stops the search there and
    /// returns false.
    pub(crate) fn admit(&self) -> bool {
        let Some(max) = self.plan.max_states else {
            let _: usize = self.visited.fetch_add(1, Ordering::Relaxed);
            return true;
        };
        let mut visited = self.visited.load(Ordering::Relaxed);
        while visited < max {
            let counted = (self.visited).compare_exchange_weak(
                visited,
                visited + 1,
                Ordering::Relaxed,
                Ordering::Relaxed,
            );
            match counted {
                Ok(_) => return true,
                Err(now) => visited = now,
            }
        }
        self.pool.stop(crate::Bound::States(max));
        false
    }

    /// Whether the run uses symmetry.
    pub(crate) fn uses_symmetry(&self) -> bool {
        self.plan.symmetry.is_some()
    }

    /// Notes that no behaviour is fair.
    pub(crate) fn note_no_fair_behavior(&self) {
        self.no_fair_behavior.store(true, Ordering::Relaxed);
    }

    /// Whether the run was aborted.
    pub(crate) fn aborted(&self) -> bool {
        self.pool.end() == End::Aborted
    }
}

/// The key of `state` under `plan`: the fingerprint of its representative under symmetry,
/// else of the state.
fn key<S: Hash>(plan: &Plan<S>, state: &S) -> u64 {
    match plan.symmetry {
        Some(representative) => fingerprint(&representative(state)),
        None => fingerprint(state),
    }
}
