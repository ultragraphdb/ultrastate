// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A world small enough to count by hand: each round, the driver acts 0 or
//! 1; the world keeps the bits as a number, or their sum when it merges.
//! Its other knobs each make it a world the explorer must refuse.

use std::cell::Cell;
use std::panic::panic_any;
use ultrastate_sweep::{Bounds, Chooser, Digester, KeptInArena, Kind, Scenario, Seen, Stepped};

thread_local! {
    /// The steps a flaky world has taken on this thread, in every run.
    static FLAKY_STEPS: Cell<u32> = const { Cell::new(0) };
    /// The worlds built on this thread.
    static BUILDS: Cell<u32> = const { Cell::new(0) };
    /// The steps taken on this thread since the last build.
    static SINCE_BUILD: Cell<u32> = const { Cell::new(0) };
}

/// What one step, counted on its thread from the last build, does
/// otherwise: its world depends on something outside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Odd {
    /// It panics once its work is done.
    Panics,
    /// It asks nothing, taking the bit 0.
    AsksNothing,
    /// It adds one more.
    AddsOne,
}

/// How a world built again, after the first on its thread, differs from
/// the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rebuilt {
    /// It does not.
    Same,
    /// Its count starts at one, not zero.
    Offset,
    /// It ends after its first step.
    Ends,
    /// Its steps panic.
    Panics,
    /// Each step asks a second decision.
    AsksMore,
    /// Its steps ask nothing, taking the bit 0.
    AsksNothing,
    /// Its build asks a decision.
    AsksInBuild,
}

/// What a step of the second round panics with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panic {
    /// It does not panic.
    Not,
    /// A text.
    Text,
    /// A number.
    Value,
}

/// A world of `rounds` rounds of one bit each.
#[derive(Clone, Copy, Debug)]
pub struct Bits {
    pub rounds: u32,
    /// Keep the sum of the bits, so that runs merge, instead of the number
    /// they spell.
    pub merging: bool,
    /// The build asks a decision, as a world must not.
    pub asks_in_build: bool,
    /// The build ignores its chooser and draws from a seed.
    pub seeded: bool,
    /// After the first round, the world swaps its chooser for a seeded one.
    pub swaps: bool,
    /// The chooser to give answers to is a spare, seeded one.
    pub spare: bool,
    /// Every fifth step on the thread adds one more: the steps depend on
    /// something outside the world.
    pub flaky: bool,
    /// Every second step on the thread draws among three, not two.
    pub flaky_asks: bool,
    pub rebuilt: Rebuilt,
    pub panics: Panic,
    /// The build panics.
    pub build_panics: bool,
    /// The step of this number since the last build on the thread, the
    /// first being 1, does otherwise.
    pub odd_step: Option<(u32, Odd)>,
}

impl Bits {
    pub const fn new(rounds: u32) -> Self {
        Self {
            rounds,
            merging: false,
            asks_in_build: false,
            seeded: false,
            swaps: false,
            spare: false,
            flaky: false,
            flaky_asks: false,
            rebuilt: Rebuilt::Same,
            panics: Panic::Not,
            build_panics: false,
            odd_step: None,
        }
    }
}

/// A world of bits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitsWorld {
    pub chooser: Chooser,
    pub spare: Chooser,
    pub round: u32,
    pub value: u32,
    /// How this world differs from the first built on its thread.
    pub rebuilt: Rebuilt,
    /// Zeroed room, as a world may hold.
    pub room: Vec<u8>,
}

/// The steps on this thread so far, this one included.
fn flaky_steps() -> u32 {
    FLAKY_STEPS.with(|steps| {
        steps.set(steps.get() + 1);
        steps.get()
    })
}

impl Scenario for Bits {
    type World = BitsWorld;

    fn build(&self, chooser: Chooser) -> BitsWorld {
        assert!(!self.build_panics, "the build panics");
        let again = BUILDS.with(|b| {
            b.set(b.get() + 1);
            b.get() > 1
        });
        SINCE_BUILD.with(|steps| steps.set(0));
        let rebuilt = if again { self.rebuilt } else { Rebuilt::Same };
        let mut chooser = if self.seeded {
            Chooser::seeded(1)
        } else {
            chooser
        };
        let asks = self.asks_in_build || rebuilt == Rebuilt::AsksInBuild;
        BitsWorld {
            value: if asks {
                chooser.below(Kind::Act, 2) as u32
            } else {
                u32::from(rebuilt == Rebuilt::Offset)
            },
            chooser,
            spare: Chooser::seeded(3),
            round: 0,
            rebuilt,
            room: vec![0; 64],
        }
    }

    fn chooser<'w>(&self, world: &'w BitsWorld) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut BitsWorld) -> &'w mut Chooser {
        if self.spare {
            &mut world.spare
        } else {
            &mut world.chooser
        }
    }

    fn step(&self, world: &mut BitsWorld) -> Stepped {
        let outcomes = if self.flaky_asks && flaky_steps().is_multiple_of(2) {
            3
        } else {
            2
        };
        let step = SINCE_BUILD.with(|steps| {
            steps.set(steps.get() + 1);
            steps.get()
        });
        let odd = self
            .odd_step
            .and_then(|(at, odd)| (at == step).then_some(odd));
        let bit = match world.rebuilt {
            _ if odd == Some(Odd::AsksNothing) => 0,
            Rebuilt::AsksNothing => 0,
            Rebuilt::AsksMore => {
                let _: u64 = world.chooser.below(Kind::Act, 2);
                world.chooser.below(Kind::Act, outcomes) as u32
            }
            Rebuilt::Panics => panic!("a world built again panics"),
            Rebuilt::Same | Rebuilt::Offset | Rebuilt::Ends | Rebuilt::AsksInBuild => {
                world.chooser.below(Kind::Act, outcomes) as u32
            }
        };
        world.value = if self.merging {
            world.value + bit
        } else {
            2 * world.value + bit
        };
        world.round += 1;
        if self.flaky {
            world.value += u32::from(flaky_steps().is_multiple_of(5));
        }
        if self.swaps {
            world.chooser = Chooser::seeded(7);
        }
        match odd {
            Some(Odd::AddsOne) => world.value += 1,
            Some(Odd::Panics) => panic!("step {step} since the build"),
            Some(Odd::AsksNothing) | None => {}
        }
        match (world.round, self.panics) {
            (2, Panic::Text) => panic!("the second round"),
            (2, Panic::Value) => panic_any(2u32),
            _ => {}
        }
        if world.round == self.rounds || world.rebuilt == Rebuilt::Ends {
            Stepped::Ended
        } else {
            Stepped::Going
        }
    }

    fn digest(&self, world: &BitsWorld, d: &mut Digester) {
        d.add(&world.round);
        d.add(&world.value);
    }

    fn same(&self, a: &BitsWorld, b: &BitsWorld) -> Option<bool> {
        Some((a.round, a.value) == (b.round, b.value))
    }

    fn seen(&self, _: &BitsWorld) -> Seen {
        Seen::new().settled(true)
    }

    fn bounds(&self) -> Bounds {
        Bounds::new()
    }
}

// SAFETY: a few integers, a little room and two choosers, built and stepped
// in place; its steps print nothing, and the counters it reads on its
// thread hold no memory.
unsafe impl KeptInArena for Bits {}
