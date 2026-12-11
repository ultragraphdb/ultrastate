// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The identifier of an actor.

mod id_fmt;

use crate::{Rewrite, RewritePlan};

/// The identifier of an actor: in an [`ActorModel`](crate::ActorModel),
/// its index among the model's actors.
#[derive(Clone, Copy, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Id(u64);

impl Id {
    /// The identifier `id`.
    pub const fn new(id: u64) -> Self {
        Id(id)
    }

    /// The identifiers of `ids`.
    pub fn vec_from<T: Into<Id>>(ids: impl IntoIterator<Item = T>) -> Vec<Id> {
        ids.into_iter().map(Into::into).collect()
    }
}

impl From<Id> for usize {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "an identifier indexes the actors of a model, held in memory"
    )]
    fn from(id: Id) -> Self {
        id.0 as usize
    }
}

impl From<usize> for Id {
    fn from(index: usize) -> Self {
        Id(index as u64)
    }
}

impl From<Id> for u64 {
    fn from(id: Id) -> Self {
        id.0
    }
}

impl Rewrite<Id> for Id {
    fn rewrite<S>(&self, plan: &RewritePlan<Id, S>) -> Self {
        plan.rewrite(self)
    }
}
