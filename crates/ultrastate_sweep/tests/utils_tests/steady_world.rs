// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A world whose steps must not allocate, as a world sealed after its
//! build: each step asks one decision, and notes whether anything on its
//! thread allocated meanwhile.

use crate::utils_tests::counted::Counted;
use ultrastate_sweep::{Bounds, Chooser, Digester, Kind, Scenario, Seen, Stepped};

/// Steps of one decision each, the answers forgotten: every round is one
/// quiet point.
#[derive(Clone, Copy, Debug)]
pub struct Steady {
    pub rounds: u32,
}

/// A world of rounds, and whether a step allocated.
#[derive(Clone, Debug)]
pub struct SteadyWorld {
    pub chooser: Chooser,
    pub round: u32,
    pub allocated: bool,
}

impl Scenario for Steady {
    type World = SteadyWorld;

    fn build(&self, chooser: Chooser) -> SteadyWorld {
        SteadyWorld {
            chooser,
            round: 0,
            allocated: false,
        }
    }

    fn chooser<'w>(&self, world: &'w SteadyWorld) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut SteadyWorld) -> &'w mut Chooser {
        &mut world.chooser
    }

    fn step(&self, world: &mut SteadyWorld) -> Stepped {
        let before = Counted::allocs();
        let _: u64 = world.chooser.below(Kind::Act, 2);
        world.allocated |= Counted::allocs() != before;
        world.round += 1;
        if world.round == self.rounds {
            Stepped::Ended
        } else {
            Stepped::Going
        }
    }

    fn digest(&self, world: &SteadyWorld, d: &mut Digester) {
        d.add(&world.round);
        d.add(&world.allocated);
    }

    fn same(&self, a: &SteadyWorld, b: &SteadyWorld) -> Option<bool> {
        Some((a.round, a.allocated) == (b.round, b.allocated))
    }

    fn seen(&self, world: &SteadyWorld) -> Seen {
        let seen = Seen::new().settled(true);
        if world.allocated {
            seen.broken(0)
        } else {
            seen
        }
    }

    fn invariants(&self) -> &'static [&'static str] {
        &["no step allocates"]
    }

    fn bounds(&self) -> Bounds {
        Bounds::new()
    }
}
