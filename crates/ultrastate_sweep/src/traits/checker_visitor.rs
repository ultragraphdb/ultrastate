// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A visitor of every state the checker visits.

use crate::{Model, Path};

/// Called with the path to each state the checker visits.
///
/// Implemented by [`PathRecorder`](crate::PathRecorder),
/// [`StateRecorder`](crate::StateRecorder), and every
/// `Fn(Path<M::State, M::Action>)`.
pub trait CheckerVisitor<M: Model> {
    /// Visits the state at the end of `path`.
    fn visit(&self, model: &M, path: Path<M::State, M::Action>);
}

impl<M, F> CheckerVisitor<M> for F
where
    M: Model,
    F: Fn(Path<M::State, M::Action>),
{
    fn visit(&self, _: &M, path: Path<M::State, M::Action>) {
        self(path);
    }
}
