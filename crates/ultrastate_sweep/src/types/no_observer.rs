// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The observer of a run given none.

use crate::{ExpansionObserver, Model};

/// The observer type of a [`CheckerBuilder`](crate::CheckerBuilder) given no observer; it
/// does nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct NoObserver;

impl<M: Model> ExpansionObserver<M> for NoObserver {
    fn expanded(&self, _: &M, _: &M::State, _: &[M::Action]) {}
}
