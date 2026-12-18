// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its `check`),
// Apache-2.0.

//! Exploring a world: in the arena, or copied by clone.

use crate::utils::walk::walk;
use crate::{ExploreError, ExploreReport, KeptInArena, Scenario};

/// Explore `scenario` on one world kept in this thread's arena: every
/// answer to every decision within its [`Bounds`](crate::Bounds), depth
/// first, going back by putting a copy of the arena's bytes in place,
/// copied only where a decision has answers left; states merged by key and
/// each first merge of a digest audited.
///
/// # Errors
///
/// [`ExploreError::NoArena`] when the binary's global allocator is not
/// [`Arena`](crate::Arena), on a target without one, or when this thread's
/// arena holds another world; otherwise each failure that
/// [`ExploreError`] names.
pub fn explore<S: KeptInArena>(scenario: &S) -> Result<ExploreReport, ExploreError> {
    #[cfg(all(unix, target_pointer_width = "64"))]
    {
        walk::<S, crate::utils::arena_keeper::ArenaKeeper<S>>(scenario)
    }
    #[cfg(not(all(unix, target_pointer_width = "64")))]
    {
        let _: &S = scenario;
        Err(ExploreError::NoArena {
            reason: "this target has no arena",
        })
    }
}

/// Explore `scenario` as [`explore`] does, on one world on the heap,
/// copied by clone: for a world that cannot be kept in the arena, or a
/// binary whose global allocator is not [`Arena`](crate::Arena).
///
/// # Errors
///
/// Each failure that [`ExploreError`] names.
pub fn explore_cloned<S: Scenario>(scenario: &S) -> Result<ExploreReport, ExploreError>
where
    S::World: Clone,
{
    walk::<S, crate::utils::clone_keeper::CloneKeeper<S>>(scenario)
}

/// Explore `scenario` as [`explore`] does, on one world on the heap that is
/// built again and its steps run again from the start wherever the walk
/// goes back: for a world that can neither be kept in the arena nor
/// cloned, such as one that holds memory its C code allocates. Each copy
/// is the answers and the steps that lead to it, and putting one back
/// costs a replay of them.
///
/// # Errors
///
/// Each failure that [`ExploreError`] names; a world that does not reach
/// a copy again as it did is [`ExploreError::Nondeterministic`].
pub fn explore_replayed<S: Scenario>(scenario: &S) -> Result<ExploreReport, ExploreError> {
    walk::<S, crate::utils::replay_keeper::ReplayKeeper<S>>(scenario)
}
