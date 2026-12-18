// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The walk's world kept in the arena.

use crate::traits::Keeper;
use crate::types::{ArenaCopy, ArenaWorld};
use crate::{Chooser, ExploreError, Kept, KeptInArena};

/// The walk's world kept in this thread's arena: a copy is the arena's
/// bytes in use, put back by copying them back.
pub(crate) struct ArenaKeeper<S: KeptInArena> {
    world: ArenaWorld<S>,
}

impl<S: KeptInArena> Keeper<S> for ArenaKeeper<S> {
    type Copy = ArenaCopy;

    fn build(scenario: &S) -> Result<Self, ExploreError> {
        // The chooser is made inside the arena, as everything the world
        // holds must be.
        ArenaWorld::build(|| scenario.build(Chooser::scripted(scenario.bounds().branching())))
            .map(|world| Self { world })
            .map_err(|reason| ExploreError::NoArena { reason })
    }

    fn world(&self) -> &S::World {
        self.world.get()
    }

    fn with<R>(&mut self, f: impl FnOnce(&mut S::World) -> R) -> R {
        self.world.with(f)
    }

    fn take(&self, _: &S, reuse: Option<ArenaCopy>, _: &[u16], _: u32) -> ArenaCopy {
        self.world.save(reuse)
    }

    fn put(&mut self, _: &S, copy: &ArenaCopy) -> Result<(), String> {
        self.world.restore(copy);
        Ok(())
    }

    fn kept() -> Kept {
        Kept::InArena
    }
}
