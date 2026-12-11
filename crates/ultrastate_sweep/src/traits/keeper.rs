// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! How the walk keeps its one world, and copies of it.

use crate::{ExploreError, Scenario};

/// How the walk keeps its one world and copies of it: in the arena, a copy
/// is the arena's bytes; elsewhere, a clone of the world.
pub(crate) trait Keeper<S: Scenario>: Sized {
    /// A copy of the world.
    type Copy;

    /// The world of `scenario`, built with the explorer's chooser.
    fn build(scenario: &S) -> Result<Self, ExploreError>;

    /// The world.
    fn world(&self) -> &S::World;

    /// Run `f` on the world, with what it allocates kept where the world
    /// is.
    fn with<R>(&mut self, f: impl FnOnce(&mut S::World) -> R) -> R;

    /// A copy of the world, made in the room of `reuse` where one is given.
    fn take(&self, reuse: Option<Self::Copy>) -> Self::Copy;

    /// Put `copy` in place of the world.
    fn put(&mut self, copy: &Self::Copy);

    /// Whether the world is kept in the arena.
    fn in_arena() -> bool;
}
