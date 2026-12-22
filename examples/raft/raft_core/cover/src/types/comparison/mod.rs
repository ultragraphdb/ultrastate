// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The states a search kept, held to a full exploration.

mod comparison_display;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use ultrastate_sweep::{Covering, ExpansionObserver, SweepError};

/// What a full exploration of a model shows of the states that a covering search kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Comparison {
    reachable: usize,
    kept: usize,
    not_covered: usize,
    kept_and_reachable: usize,
}

/// The kept states by control, and what the exploration has shown of them so far.
struct Seen<M: Covering> {
    kept: HashMap<M::Control, Vec<M::State>>,
    not_covered: AtomicUsize,
    reached: AtomicUsize,
}

/// Counts each state expanded; the checker's threads share the counts.
struct Count<M: Covering>(Arc<Seen<M>>);

impl<M> ExpansionObserver<M> for Count<M>
where
    M: Covering,
    M::State: PartialEq,
{
    fn expanded(&self, model: &M, state: &M::State, _: &[M::Action]) {
        let same = self.0.kept.get(&model.control(state));
        let same = same.map_or(&[][..], Vec::as_slice);
        if !same.iter().any(|kept| model.covers(kept, state)) {
            let _: usize = self.0.not_covered.fetch_add(1, Ordering::Relaxed);
        }
        if same.contains(state) {
            let _: usize = self.0.reached.fetch_add(1, Ordering::Relaxed);
        }
    }
}

impl Comparison {
    /// Explores every state of `model` on `threads` threads and compares them with `kept`.
    ///
    /// # Errors
    ///
    /// The error of the exploration, if it did not visit every state.
    pub fn of<M>(model: M, kept: &[M::State], threads: usize) -> Result<Self, SweepError>
    where
        M: Covering + Send + Sync + 'static,
        M::State: Clone + PartialEq + std::hash::Hash + Send + Sync + 'static,
        M::Action: Clone + Send + Sync + 'static,
        M::Control: Send + Sync + 'static,
    {
        let mut by_control: HashMap<M::Control, Vec<M::State>> = HashMap::new();
        for state in kept {
            let same = by_control.entry(model.control(state)).or_default();
            same.push(state.clone());
        }
        let seen = Arc::new(Seen {
            kept: by_control,
            not_covered: AtomicUsize::new(0),
            reached: AtomicUsize::new(0),
        });
        let checker = model.checker().threads(threads);
        let checker = checker.observer(Count(Arc::clone(&seen)));
        let receipt = checker.spawn_bfs().join().outcome()?;
        Ok(Self {
            reachable: receipt.states(),
            kept: kept.len(),
            not_covered: seen.not_covered.load(Ordering::Relaxed),
            kept_and_reachable: seen.reached.load(Ordering::Relaxed),
        })
    }

    /// The reachable states.
    #[must_use]
    pub const fn reachable(&self) -> usize {
        self.reachable
    }

    /// The reachable states that no kept state covers.
    #[must_use]
    pub const fn not_covered(&self) -> usize {
        self.not_covered
    }

    /// The kept states that are not reachable.
    #[must_use]
    pub const fn not_reachable(&self) -> usize {
        self.kept.saturating_sub(self.kept_and_reachable)
    }

    /// Whether every reachable state is covered and every kept state is reachable.
    #[must_use]
    pub const fn agrees(&self) -> bool {
        self.not_covered == 0 && self.not_reachable() == 0
    }
}
