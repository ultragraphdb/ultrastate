// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The commands of an `Out` as a slice, collected and iterated.

use super::ActorCommand;
use crate::{Actor, Out};
use std::fmt::{self, Debug, Formatter};
use std::ops::Deref;

impl<A: Actor> Default for Out<A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<A: Actor> Debug for Out<A> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<A: Actor> Deref for Out<A> {
    type Target = [ActorCommand<A>];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<A: Actor> FromIterator<ActorCommand<A>> for Out<A> {
    fn from_iter<I: IntoIterator<Item = ActorCommand<A>>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<A: Actor> IntoIterator for Out<A> {
    type Item = ActorCommand<A>;
    type IntoIter = std::vec::IntoIter<ActorCommand<A>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
