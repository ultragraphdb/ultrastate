// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! How the walk keeps its one world, and copies of it.

use crate::{ExploreError, Kept, Scenario};

/// How the walk keeps its one world and copies of it: in the arena, a copy
/// is the arena's bytes; on the heap, a clone of the world; by replay, the
/// answers and steps that lead to it.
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

    /// A copy of the world, which `answers` lead to in `steps` steps, made
    /// in the room of `reuse` where one is given.
    fn take(
        &self,
        scenario: &S,
        reuse: Option<Self::Copy>,
        answers: &[u16],
        steps: u32,
    ) -> Self::Copy;

    /// Put `copy` in place of the world; how it failed when the world
    /// cannot be brought back to it.
    fn put(&mut self, scenario: &S, copy: &Self::Copy) -> Result<(), String>;

    /// Where the world is kept.
    fn kept() -> Kept;
}
