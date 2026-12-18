// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The arena as the global allocator while a step panics: what a panic
//! caught in a step allocates, and what a drop allocates as a panic
//! unwinds, stays in the world's region and is put back with it.

use std::hint::black_box;
use std::panic::{catch_unwind, AssertUnwindSafe};
use ultrastate_sweep::{
    explore, explore_cloned, Bounds, Chooser, Digester, ExploreReport, KeptInArena, Kind, Scenario,
    Seen, Stepped,
};

/// What the first step keeps from a panic it catches.
#[derive(Clone, Copy, Debug)]
enum Keeps {
    /// The panic's message.
    Message,
    /// A vector a drop grows while the panic unwinds.
    Grown,
}

/// Two steps: the first catches a panic and keeps what `Keeps` says; the
/// second asks one of three acts and drops it.
struct CaughtPanic(Keeps);

/// What the first step kept, and the steps taken.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CaughtWorld {
    chooser: Chooser,
    message: Option<String>,
    grown: Vec<u64>,
    steps: u8,
}

/// Grows its vector by a thousand words when dropped.
struct Grow<'v>(&'v mut Vec<u64>);

impl Drop for Grow<'_> {
    fn drop(&mut self) {
        self.0.extend(0..1_000);
    }
}

impl Scenario for CaughtPanic {
    type World = CaughtWorld;

    fn build(&self, chooser: Chooser) -> CaughtWorld {
        CaughtWorld {
            chooser,
            message: None,
            grown: Vec::with_capacity(1),
            steps: 0,
        }
    }

    fn chooser<'w>(&self, world: &'w CaughtWorld) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut CaughtWorld) -> &'w mut Chooser {
        &mut world.chooser
    }

    fn step(&self, world: &mut CaughtWorld) -> Stepped {
        world.steps += 1;
        if world.steps == 1 {
            match self.0 {
                Keeps::Message => {
                    let payload = catch_unwind(|| panic!("boom {}", black_box(42))).unwrap_err();
                    world.message = payload.downcast::<String>().ok().map(|text| *text);
                }
                Keeps::Grown => {
                    let grown = &mut world.grown;
                    let caught = catch_unwind(AssertUnwindSafe(|| {
                        let _grow = Grow(grown);
                        panic!("unwinding");
                    }));
                    assert!(caught.is_err());
                }
            }
            return Stepped::Going;
        }
        let _: u64 = world.chooser.below(Kind::Act, 3);
        world.message = None;
        world.grown = Vec::new();
        Stepped::Ended
    }

    fn digest(&self, world: &CaughtWorld, d: &mut Digester) {
        d.add(&world.message);
        d.add(&world.grown);
        d.add(&world.steps);
    }

    fn same(&self, a: &CaughtWorld, b: &CaughtWorld) -> Option<bool> {
        Some((&a.message, &a.grown, a.steps) == (&b.message, &b.grown, b.steps))
    }

    fn seen(&self, _: &CaughtWorld) -> Seen {
        Seen::new().settled(true)
    }

    fn bounds(&self) -> Bounds {
        Bounds::new()
    }
}

// SAFETY: a chooser, a message and a vector, each allocated by a step; the
// panics are caught in the step that raises them.
unsafe impl KeptInArena for CaughtPanic {}

/// Explore `keeps` in the arena and by clone: two states (the act the
/// second step asks, and the end its three answers merge at), and two
/// copies (the start's, and the first step's quiet point, which holds what
/// the panic left and is put back for the second and third answers).
fn explored(keeps: Keeps) {
    let counts = |r: &ExploreReport| [r.states(), r.events(), r.copies(), r.rerun(), r.audits()];
    let report = explore(&CaughtPanic(keeps)).unwrap();
    assert_eq!(counts(&report), [2, 3, 2, 1, 1], "{report}");
    let cloned = explore_cloned(&CaughtPanic(keeps)).unwrap();
    assert_eq!(counts(&cloned), counts(&report));
}

#[test]
fn a_caught_panics_message_kept_in_the_world_is_put_back_with_it() {
    explored(Keeps::Message);
}

#[test]
fn a_vector_a_drop_grows_while_a_panic_unwinds_is_put_back_with_the_world() {
    explored(Keeps::Grown);
}
