// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The walk's world copied by clone.

use crate::traits::Keeper;
use crate::{Chooser, ExploreError, Kept, Scenario};

/// The walk's world on the heap: a copy is a clone of it, put back by
/// cloning it into the world. For a world that cannot be kept in the
/// arena, or a binary whose global allocator is not the arena.
pub(crate) struct CloneKeeper<S: Scenario> {
    world: S::World,
}

impl<S: Scenario> Keeper<S> for CloneKeeper<S>
where
    S::World: Clone,
{
    type Copy = S::World;

    fn build(scenario: &S) -> Result<Self, ExploreError> {
        let world = scenario.build(Chooser::scripted(scenario.bounds().branching()));
        Ok(Self { world })
    }

    fn world(&self) -> &S::World {
        &self.world
    }

    fn with<R>(&mut self, f: impl FnOnce(&mut S::World) -> R) -> R {
        f(&mut self.world)
    }

    fn take(&self, _: &S, reuse: Option<S::World>, _: &[u16], _: u32) -> S::World {
        match reuse {
            Some(mut copy) => {
                copy.clone_from(&self.world);
                copy
            }
            None => self.world.clone(),
        }
    }

    fn put(&mut self, _: &S, copy: &S::World) -> Result<(), String> {
        self.world.clone_from(copy);
        Ok(())
    }

    fn kept() -> Kept {
        Kept::ByClone
    }
}
