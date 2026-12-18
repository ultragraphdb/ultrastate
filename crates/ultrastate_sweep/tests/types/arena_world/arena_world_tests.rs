// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A panic that leaves a world kept in the arena carries its message out of
//! the arena, where the next world on the thread cannot overwrite it.

use std::cell::Cell;
use std::hint::black_box;
use std::panic::{catch_unwind, panic_any};
use ultrastate_sweep::{
    explore, Bounds, Chooser, Digester, KeptInArena, Kind, Scenario, Seen, Stepped,
};

thread_local! {
    /// The calls of `chooser_mut` on this thread.
    static CHOOSER_CALLS: Cell<u32> = const { Cell::new(0) };
}

/// Where a world panics, if it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Panics {
    /// Nowhere: its build and each step fill the arena with `#`.
    Not,
    /// In its build, with a `String` made before the panic.
    InBuild,
    /// In its second `chooser_mut`, outside any step.
    InChooser,
}

/// A world of one act a round, for four rounds, that panics where
/// `Panics` says.
struct Panicky(Panics);

/// The message of each panic.
const BUILD_MESSAGE: &str = "the build failed, and this text is long enough to be overwritten";

#[derive(Clone, Debug)]
struct PanickyWorld {
    chooser: Chooser,
    fill: Vec<u8>,
    rounds: u32,
}

impl Scenario for Panicky {
    type World = PanickyWorld;

    fn build(&self, chooser: Chooser) -> PanickyWorld {
        if self.0 == Panics::InBuild {
            panic_any(String::from(BUILD_MESSAGE));
        }
        CHOOSER_CALLS.with(|c| c.set(0));
        PanickyWorld {
            chooser,
            fill: vec![b'#'; 1 << 12],
            rounds: 0,
        }
    }

    fn chooser<'w>(&self, world: &'w PanickyWorld) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut PanickyWorld) -> &'w mut Chooser {
        let calls = CHOOSER_CALLS.with(|c| {
            c.set(c.get() + 1);
            c.get()
        });
        if self.0 == Panics::InChooser && calls == 2 {
            panic!("the chooser of call {}", black_box(calls));
        }
        &mut world.chooser
    }

    fn step(&self, world: &mut PanickyWorld) -> Stepped {
        let _: u64 = world.chooser.below(Kind::Act, 2);
        // A fresh block each step, at the top of the arena.
        world.fill = vec![b'#'; world.fill.len() + 64];
        world.rounds += 1;
        if world.rounds == 4 {
            Stepped::Ended
        } else {
            Stepped::Going
        }
    }

    fn digest(&self, world: &PanickyWorld, d: &mut Digester) {
        d.add(&world.rounds);
    }

    fn same(&self, a: &PanickyWorld, b: &PanickyWorld) -> Option<bool> {
        Some(a.rounds == b.rounds)
    }

    fn seen(&self, _: &PanickyWorld) -> Seen {
        Seen::new().settled(true)
    }

    fn bounds(&self) -> Bounds {
        Bounds::new()
    }
}

// SAFETY: a chooser, a filled vector and a count, each allocated by the
// build or a step; the counter of calls holds no memory.
unsafe impl KeptInArena for Panicky {}

/// The message `panics` raises out of `explore`, read after another
/// exploration on the thread.
fn message_after_another_exploration(panics: Panics) -> String {
    let payload = catch_unwind(|| explore(&Panicky(panics))).unwrap_err();
    assert!(explore(&Panicky(Panics::Not)).is_ok());
    payload
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default()
}

#[test]
fn a_builds_panic_message_outlives_the_next_exploration() {
    assert_eq!(
        message_after_another_exploration(Panics::InBuild),
        BUILD_MESSAGE
    );
}

#[test]
fn a_panic_outside_a_step_carries_its_message_out_of_the_arena() {
    assert_eq!(
        message_after_another_exploration(Panics::InChooser),
        "the chooser of call 2"
    );
}
