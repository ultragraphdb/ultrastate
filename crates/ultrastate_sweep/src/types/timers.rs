// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The timers an actor has set.

use crate::{HashableHashSet, Id, Rewrite, RewritePlan};
use std::hash::Hash;

/// The timers an actor has set; each may fire at any step.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct Timers<T: Hash + Eq>(HashableHashSet<T>);

impl<T: Hash + Eq> Timers<T> {
    /// No timer set.
    pub fn new() -> Self {
        Self(HashableHashSet::new())
    }

    /// Sets `timer`; returns whether it was not set.
    pub fn set(&mut self, timer: T) -> bool {
        self.0.insert(timer)
    }

    /// Cancels `timer`; returns whether it was set.
    pub fn cancel(&mut self, timer: &T) -> bool {
        self.0.remove(timer)
    }

    /// Cancels every timer.
    pub fn cancel_all(&mut self) {
        self.0.clear();
    }

    /// The timers set, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.iter()
    }
}

impl<T: Hash + Eq> Default for Timers<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Eq + Hash + Clone> Rewrite<Id> for Timers<T> {
    /// The timers, unchanged: a timer names no actor.
    fn rewrite<S>(&self, _plan: &RewritePlan<Id, S>) -> Self {
        self.clone()
    }
}
