// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A binary whose global allocator is not the arena: an exploration in the
//! arena is refused, and one copied by clone runs.

use ultrastate_sweep::{
    explore, explore_cloned, Bounds, Chooser, Digester, ExploreError, KeptInArena, Kind, Scenario,
    Seen, Stepped,
};

/// One round of one bit.
struct Bit;

impl Scenario for Bit {
    type World = (Chooser, u64);

    fn build(&self, chooser: Chooser) -> (Chooser, u64) {
        (chooser, 0)
    }

    fn chooser<'w>(&self, world: &'w (Chooser, u64)) -> &'w Chooser {
        &world.0
    }

    fn chooser_mut<'w>(&self, world: &'w mut (Chooser, u64)) -> &'w mut Chooser {
        &mut world.0
    }

    fn step(&self, world: &mut (Chooser, u64)) -> Stepped {
        world.1 = 1 + world.0.below(Kind::Act, 2);
        Stepped::Ended
    }

    fn digest(&self, world: &(Chooser, u64), d: &mut Digester) {
        d.add(&world.1);
    }

    fn same(&self, a: &(Chooser, u64), b: &(Chooser, u64)) -> Option<bool> {
        Some(a.1 == b.1)
    }

    fn seen(&self, _: &(Chooser, u64)) -> Seen {
        Seen::new().settled(true)
    }

    fn bounds(&self) -> Bounds {
        Bounds::new()
    }
}

// SAFETY: an integer and a chooser, built and stepped in place.
unsafe impl KeptInArena for Bit {}

#[test]
fn without_the_arena_installed_an_exploration_in_it_is_refused() {
    assert_eq!(
        explore(&Bit),
        Err(ExploreError::NoArena {
            reason: "the global allocator is not ultrastate_sweep::Arena"
        })
    );
    let report = explore_cloned(&Bit).unwrap();
    assert_eq!((report.states(), report.events()), (3, 2));
}
