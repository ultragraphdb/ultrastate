// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A visitor that records the states visited, in order.

use crate::{CheckerVisitor, Model, Path};
use std::sync::{Arc, Mutex, PoisonError};

/// A [`CheckerVisitor`] that records each state visited, in the order
/// visited. States generated but not visited yet are not recorded.
pub struct StateRecorder<M: Model>(Arc<Mutex<Vec<M::State>>>);

impl<M> CheckerVisitor<M> for StateRecorder<M>
where
    M: Model,
    M::State: Clone,
{
    fn visit(&self, _: &M, path: Path<M::State, M::Action>) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(path.last_state().clone());
    }
}

impl<M> StateRecorder<M>
where
    M: Model,
    M::State: Clone,
{
    /// A recorder, and a function that returns the states recorded so far.
    pub fn new_with_accessor() -> (Self, impl Fn() -> Vec<M::State>) {
        let recorder = Self(Arc::new(Mutex::new(Vec::new())));
        let states = Arc::clone(&recorder.0);
        let accessor = move || {
            states
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        };
        (recorder, accessor)
    }
}
