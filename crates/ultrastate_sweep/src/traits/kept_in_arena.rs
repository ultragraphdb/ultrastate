// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its `in_arena`),
// Apache-2.0.

//! A scenario whose world may be kept in an arena.

use crate::Scenario;

/// A [`Scenario`] whose world [`explore`](crate::explore) may keep in this
/// thread's arena ([`Arena`](crate::Arena)), going back by copying the
/// arena's bytes back in place.
///
/// While the build and each step run, everything the thread allocates
/// comes from the arena, also while a panic unwinds: a payload and message
/// of a panic caught in a step, and what a drop allocates or grows as a
/// panic unwinds, lie in the arena and may be kept in the world. The panic
/// hook runs with the arena off: the first exploration in the arena wraps
/// the hook set then. A panic that leaves the build, or the explorer's
/// calls on the world outside a step, is raised again as a `String` of its
/// message made outside the arena: "a panic without a message" for a
/// payload that is neither a `&str` nor a `String`.
///
/// # Safety
///
/// Putting a copy of the arena's bytes back is sound only for a world that
/// lies wholly in the arena. Whoever implements this trait promises that:
///
/// - the world holds only what its build and its steps allocated, and
///   references to the program's static data: no memory, handle or
///   reference count from outside the arena that a step changes or frees
///   (an `Arc` shared with the scenario, a file, a thread);
/// - nothing outside the world keeps a pointer to what the build or a step
///   allocates once that build or step is over: a step prints nothing,
///   initialises and fills no global or thread-local state, and sets no
///   panic hook; a hook set after the first exploration in the arena runs
///   with the arena on, and keeps nothing it allocates;
/// - [`chooser`](Scenario::chooser), [`digest`](Scenario::digest),
///   [`same`](Scenario::same) and [`seen`](Scenario::seen) change nothing
///   in the world.
///
/// The world is never dropped: its memory is the arena's, emptied by the
/// next exploration on the thread.
pub unsafe trait KeptInArena: Scenario {}
