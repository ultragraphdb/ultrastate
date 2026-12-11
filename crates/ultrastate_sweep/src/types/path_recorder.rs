// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A visitor that records the paths to the states visited.

use crate::{CheckerVisitor, Model, Path};
use std::collections::HashSet;
use std::hash::Hash;
use std::sync::{Arc, Mutex, PoisonError};

/// The set of paths a [`PathRecorder`] shares with its accessor.
type Paths<M> = Arc<Mutex<Recorded<M>>>;

/// The paths a [`PathRecorder`] recorded.
type Recorded<M> = HashSet<Path<<M as Model>::State, <M as Model>::Action>>;

/// A [`CheckerVisitor`] that records the path to each state visited.
pub struct PathRecorder<M: Model>(Paths<M>);

impl<M> CheckerVisitor<M> for PathRecorder<M>
where
    M: Model,
    M::Action: Eq + Hash,
    M::State: Eq + Hash,
{
    fn visit(&self, _: &M, path: Path<M::State, M::Action>) {
        let _: bool = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(path);
    }
}

impl<M> PathRecorder<M>
where
    M: Model,
    M::Action: Clone,
    M::State: Clone,
{
    /// A recorder, and a function that returns the paths recorded so far.
    pub fn new_with_accessor() -> (Self, impl Fn() -> Recorded<M>) {
        let recorder = Self(Arc::new(Mutex::new(HashSet::new())));
        let paths = Arc::clone(&recorder.0);
        let accessor = move || paths.lock().unwrap_or_else(PoisonError::into_inner).clone();
        (recorder, accessor)
    }
}
