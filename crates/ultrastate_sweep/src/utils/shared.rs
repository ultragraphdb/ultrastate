// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! What the checker's threads share: the model, the states generated, the
//! discoveries, the counts and the frontier's market.

use crate::types::Representation;
use crate::utils::eventually_bits::EventuallyBits;
use crate::utils::fingerprint::{fingerprint, BuildFingerprintHasher};
use crate::utils::job::Job;
use crate::utils::job_broker::JobBroker;
use crate::utils::settings::Settings;
use crate::utils::trail::Trail;
use crate::{Bound, Expectation, Model, Path, Property, Receipt, SweepError};
use dashmap::{DashMap, DashSet};
use std::collections::VecDeque;
use std::hash::Hash;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The state of a run that its threads share.
pub(crate) struct Shared<M: Model> {
    pub(crate) model: M,
    pub(crate) properties: Vec<Property<M>>,
    pub(crate) settings: Settings<M::State>,
    pub(crate) started: Instant,
    pub(crate) generated: DashSet<u64, BuildFingerprintHasher>,
    /// The keys of the next states of states at the depth bound that were
    /// not generated when those states were visited.
    pub(crate) cut: DashSet<u64, BuildFingerprintHasher>,
    pub(crate) discoveries: DashMap<&'static str, Path<M::State, M::Action>>,
    pub(crate) visited: AtomicUsize,
    pub(crate) events: AtomicUsize,
    pub(crate) steps: AtomicUsize,
    pub(crate) depth: AtomicUsize,
    pub(crate) error: Mutex<Option<SweepError>>,
    pub(crate) broker: JobBroker<Job<M::State>>,
}

impl<M> Shared<M>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    /// A run of `model` under `settings`, its initial states within the
    /// boundary on the frontier, each once.
    pub(crate) fn new(model: M, settings: Settings<M::State>) -> Self {
        let properties = model.properties();
        let mut eventually = EventuallyBits::default();
        for (index, property) in properties.iter().enumerate() {
            if property.expectation() == Expectation::Eventually {
                eventually.insert(index);
            }
        }
        let generated = DashSet::default();
        let mut jobs = VecDeque::new();
        for (index, state) in model.init_states().into_iter().enumerate() {
            if !model.within_boundary(&state) {
                continue;
            }
            let ebits = unsatisfied(&model, &properties, &eventually, &state);
            if generated.insert(key_of(settings.symmetry, &state, &ebits)) {
                jobs.push_back(Job {
                    state,
                    path: Trail::root(index),
                    ebits,
                    depth: 0,
                });
            }
        }
        let broker = JobBroker::new(settings.threads, jobs);
        Self {
            model,
            properties,
            settings,
            started: Instant::now(),
            generated,
            cut: DashSet::default(),
            discoveries: DashMap::new(),
            visited: AtomicUsize::new(0),
            events: AtomicUsize::new(0),
            steps: AtomicUsize::new(0),
            depth: AtomicUsize::new(0),
            error: Mutex::new(None),
            broker,
        }
    }

    /// The key under which `state` is generated when the path to it, the
    /// state included, leaves the `eventually` properties of `ebits`
    /// unsatisfied; see [`key_of`].
    pub(crate) fn key(&self, state: &M::State, ebits: &EventuallyBits) -> u64 {
        key_of(self.settings.symmetry, state, ebits)
    }

    /// The bits of `ebits` whose `eventually` properties `state` does not
    /// satisfy.
    pub(crate) fn unsatisfied(&self, ebits: &EventuallyBits, state: &M::State) -> EventuallyBits {
        unsatisfied(&self.model, &self.properties, ebits, state)
    }

    /// Counts a visit, unless the bound of states visited is reached; then
    /// stops the market at that bound and returns false.
    pub(crate) fn reserve_visit(&self) -> bool {
        let Some(max) = self.settings.max_states else {
            let _: usize = self.visited.fetch_add(1, Ordering::Relaxed);
            return true;
        };
        let mut visited = self.visited.load(Ordering::Relaxed);
        while visited < max {
            match self.visited.compare_exchange_weak(
                visited,
                visited + 1,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return true,
                Err(current) => visited = current,
            }
        }
        self.broker.stop(Bound::States(max));
        false
    }

    /// Records the path to `job`'s state as the discovery of `property`,
    /// unless it has one.
    pub(crate) fn discover(&self, property: &Property<M>, job: &Job<M::State>) {
        if self.discoveries.contains_key(property.name()) {
            return;
        }
        match self.path_to(job) {
            Ok(path) => drop(self.discoveries.entry(property.name()).or_insert(path)),
            Err(error) => self.record_error(error),
        }
    }

    /// The path to `job`'s state, replayed from its action indices.
    ///
    /// # Errors
    ///
    /// [`SweepError::Replay`] if the indices do not replay, or replay to a
    /// state of another fingerprint.
    pub(crate) fn path_to(
        &self,
        job: &Job<M::State>,
    ) -> Result<Path<M::State, M::Action>, SweepError> {
        Path::from_action_indices_to(&self.model, &job.path.indices(), fingerprint(&job.state))
    }

    /// Records `error`, unless an error is recorded already, and aborts the
    /// run.
    pub(crate) fn record_error(&self, error: SweepError) {
        let mut slot = self.error.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            *slot = Some(error);
        }
        drop(slot);
        self.broker.abort();
    }

    /// The error recorded, if any.
    pub(crate) fn error(&self) -> Option<SweepError> {
        self.error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The counts so far, with `elapsed` as the time taken.
    pub(crate) fn receipt(&self, elapsed: Duration) -> Receipt {
        Receipt::new(
            self.visited.load(Ordering::Relaxed),
            self.events.load(Ordering::Relaxed),
            self.steps.load(Ordering::Relaxed),
            self.depth.load(Ordering::Relaxed),
            elapsed,
        )
    }

    /// The bound that ended the run, if one did: the bound a thread stopped
    /// it at, else the depth bound if a next state cut at it was never
    /// generated.
    pub(crate) fn bound(&self) -> Option<Bound> {
        let stopped = self.broker.stopped();
        match (stopped, self.settings.max_depth) {
            (Some(bound), _) => Some(bound),
            (None, Some(depth)) if self.cut_unvisited() => Some(Bound::Depth(depth)),
            (None, _) => None,
        }
    }

    /// Whether a next state cut at the depth bound was never generated.
    fn cut_unvisited(&self) -> bool {
        self.cut
            .iter()
            .any(|key| !self.generated.contains(key.key()))
    }
}

/// The key of `state` under `symmetry`, when the path to it leaves the
/// `eventually` properties of `ebits` unsatisfied: the fingerprint of its
/// representative under symmetry, else of the state; with a bit of `ebits`
/// set, the fingerprint of that fingerprint and `ebits`.
fn key_of<S: Hash>(symmetry: Option<Representation<S>>, state: &S, ebits: &EventuallyBits) -> u64 {
    let state_key = match symmetry {
        Some(representative) => fingerprint(&representative(state)),
        None => fingerprint(state),
    };
    if ebits.is_clear() {
        state_key
    } else {
        fingerprint(&(state_key, ebits))
    }
}

/// The bits of `ebits` whose `eventually` properties of `properties` do not
/// hold in `state`.
fn unsatisfied<M: Model>(
    model: &M,
    properties: &[Property<M>],
    ebits: &EventuallyBits,
    state: &M::State,
) -> EventuallyBits {
    let mut left = EventuallyBits::default();
    for (index, property) in properties.iter().enumerate() {
        if ebits.contains(index) && !property.holds(model, state) {
            left.insert(index);
        }
    }
    left
}
