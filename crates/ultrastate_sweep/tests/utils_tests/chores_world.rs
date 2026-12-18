// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A world of chores: each step does one; the step after the last finds
//! none left and ends the run without changing anything.

use ultrastate_sweep::{Bounds, Chooser, Digester, KeptInArena, Kind, Scenario, Seen, Stepped};

/// `chores` chores to do, with the first step asking which `helpers` of
/// helpers does them.
#[derive(Clone, Copy, Debug)]
pub struct Chores {
    pub chores: u32,
    pub helpers: u64,
    /// The step that finds no chore left ends the run; otherwise it says
    /// there is more to do.
    pub ends: bool,
    /// Whether the world counts as settled with no chore left.
    pub settles: bool,
}

impl Chores {
    pub const fn new(chores: u32) -> Self {
        Self {
            chores,
            helpers: 1,
            ends: true,
            settles: true,
        }
    }
}

/// The chores left, and the helper doing them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoresWorld {
    pub chooser: Chooser,
    pub left: u32,
    pub helper: u64,
}

impl Scenario for Chores {
    type World = ChoresWorld;

    fn build(&self, chooser: Chooser) -> ChoresWorld {
        ChoresWorld {
            chooser,
            left: self.chores,
            helper: 0,
        }
    }

    fn chooser<'w>(&self, world: &'w ChoresWorld) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut ChoresWorld) -> &'w mut Chooser {
        &mut world.chooser
    }

    fn step(&self, world: &mut ChoresWorld) -> Stepped {
        if world.left == self.chores {
            world.helper = world.chooser.below(Kind::Act, self.helpers);
        }
        if world.left == 0 {
            return if self.ends {
                Stepped::Ended
            } else {
                Stepped::Going
            };
        }
        world.left -= 1;
        Stepped::Going
    }

    fn digest(&self, world: &ChoresWorld, d: &mut Digester) {
        d.add(&world.left);
        d.add(&world.helper);
    }

    fn same(&self, a: &ChoresWorld, b: &ChoresWorld) -> Option<bool> {
        Some((a.left, a.helper) == (b.left, b.helper))
    }

    fn seen(&self, world: &ChoresWorld) -> Seen {
        Seen::new().settled(self.settles && world.left == 0)
    }

    fn bounds(&self) -> Bounds {
        Bounds::new().depth(10)
    }
}

// SAFETY: two integers and a chooser, stepped in place.
unsafe impl KeptInArena for Chores {}
