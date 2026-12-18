// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The arena: a thread keeps one world in it at a time; everything else
//! the binary allocates is the system's, and is freed as ever; the region
//! of a thread that ended is taken over by the next.

use crate::utils_tests::bits_world::Bits;
use crate::utils_tests::counted::Counted;
use ultrastate_sweep::{
    explore, Bounds, Chooser, Digester, ExploreError, KeptInArena, Scenario, Seen, Stepped,
};

/// A world whose one step explores another world on the same thread.
struct Nesting;

/// What the inner exploration came to.
#[derive(Clone, Debug, PartialEq, Eq)]
struct NestingWorld {
    chooser: Chooser,
    refused: bool,
}

impl Scenario for Nesting {
    type World = NestingWorld;

    fn build(&self, chooser: Chooser) -> NestingWorld {
        NestingWorld {
            chooser,
            refused: false,
        }
    }

    fn chooser<'w>(&self, world: &'w NestingWorld) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut NestingWorld) -> &'w mut Chooser {
        &mut world.chooser
    }

    fn step(&self, world: &mut NestingWorld) -> Stepped {
        world.refused = explore(&Bits::new(1))
            == Err(ExploreError::NoArena {
                reason: "this thread's arena holds another world",
            });
        Stepped::Ended
    }

    fn digest(&self, world: &NestingWorld, d: &mut Digester) {
        d.add(&world.refused);
    }

    fn same(&self, a: &NestingWorld, b: &NestingWorld) -> Option<bool> {
        Some(a.refused == b.refused)
    }

    fn seen(&self, world: &NestingWorld) -> Seen {
        Seen::new()
            .settled(true)
            .reached(usize::from(world.refused))
    }

    fn cases(&self) -> &'static [&'static str] {
        &["never refused", "refused"]
    }

    fn bounds(&self) -> Bounds {
        Bounds::new()
    }
}

// SAFETY: a flag and a chooser; the inner exploration is refused before it
// allocates anything that outlives the step.
unsafe impl KeptInArena for Nesting {}

#[test]
fn a_thread_keeps_one_world_in_its_arena_at_a_time() {
    // The root reaches "never refused"; the step's end, "refused".
    let report = explore(&Nesting).unwrap();
    assert_eq!(report.states(), 1, "{report}");
}

#[test]
fn a_thread_explores_again_once_its_world_is_done() {
    let first = explore(&Bits::new(3)).unwrap();
    let second = explore(&Bits::new(3)).unwrap();
    assert_eq!(first.states(), second.states());
}

#[test]
fn memory_outside_an_exploration_is_allocated_and_freed_as_ever() {
    let mut grown: Vec<u64> = Vec::new();
    for i in 0..100_000 {
        grown.push(i);
    }
    let text: String = (b'a'..=b'z').cycle().take(1_000).map(char::from).collect();
    assert_eq!(grown.iter().sum::<u64>(), 4_999_950_000);
    assert_eq!(text.len(), 1_000);
    let zeroed = vec![0u8; 1 << 16];
    assert!(zeroed.iter().all(|b| *b == 0));
}

#[test]
fn a_build_that_panics_frees_the_arena_for_the_next_world() {
    let panicking = Bits {
        build_panics: true,
        ..Bits::new(2)
    };
    let caught = std::panic::catch_unwind(|| explore(&panicking));
    assert!(caught.is_err());
    assert_eq!(explore(&Bits::new(2)).unwrap().states(), 7);
}

#[test]
fn memory_the_arena_did_not_give_is_freed_by_the_allocator_it_wraps() {
    // An exploration first, so that this thread has a region to tell the
    // system's memory apart from.
    assert_eq!(explore(&Bits::new(1)).unwrap().states(), 3);
    for size in [1, 100, 1 << 20] {
        let boxed = std::hint::black_box(vec![7u8; size]);
        let before = Counted::frees();
        drop(boxed);
        assert_eq!(Counted::frees(), before + 1, "{size} bytes");
    }
}

#[test]
fn threads_that_end_hand_their_regions_on_to_the_next() {
    // More threads than the 1,024 regions the arena has, one after another:
    // each takes over the region the one before handed back.
    for _ in 0..1_100 {
        let explored = std::thread::spawn(|| explore(&Bits::new(1)))
            .join()
            .unwrap();
        assert_eq!(explored.unwrap().states(), 3);
    }
}
