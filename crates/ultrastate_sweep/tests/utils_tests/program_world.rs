// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A world drawn at random from a seed: a value among a few, and for each
//! value a step that draws up to two numbers and may ask a fault, then
//! moves to the value they sum to, going on or ending.

use ultrastate_sweep::{
    Bounds, Chooser, Digest, Digester, Fault, KeptInArena, Kind, Prng, Scenario, Seen, Stepped,
};

/// The values a world may hold.
pub const VALUES: u64 = 4;

/// The fault a step may ask.
pub const GLITCH: Fault = Fault::new("glitch");

/// One draw of a step: `below(kind, n)`, weighed by `weight`.
#[derive(Clone, Copy, Debug)]
pub struct Draw {
    pub kind: Kind,
    pub n: u64,
    pub weight: u64,
}

/// The step taken at one value.
#[derive(Clone, Debug)]
pub struct Op {
    /// The draws, none to two.
    pub draws: Vec<Draw>,
    /// The weight of the fault, when the step asks one.
    pub fault: Option<u64>,
    pub add: u64,
    /// The value the step ends the run at, going on at any other.
    pub ends_at: Option<u64>,
}

/// A world of a value and the step taken at each value.
#[derive(Clone, Debug)]
pub struct Program {
    /// The step at each value.
    pub ops: Vec<Op>,
    /// The value the one invariant forbids.
    pub bad: Option<u64>,
    /// The value a run must not end at, unsettled.
    pub unsettled: Option<u64>,
    pub bounds: Bounds,
}

impl Program {
    /// A program drawn from `rng`: depths 3 to 5, up to two faults, an
    /// order budget or none, and repeats allowed one time in two.
    pub fn random(rng: &mut Prng) -> Self {
        let kinds = [Kind::Pick, Kind::Act, Kind::Size];
        let ops = (0..VALUES)
            .map(|_| Op {
                draws: (0..rng.below(3))
                    .map(|_| Draw {
                        kind: kinds[rng.below(3) as usize],
                        n: 1 + rng.below(3),
                        weight: 1 + rng.below(3),
                    })
                    .collect(),
                fault: (rng.below(2) == 0).then(|| 1 + rng.below(3)),
                add: rng.below(VALUES),
                ends_at: (rng.below(2) == 0).then(|| rng.below(VALUES)),
            })
            .collect();
        let bad = (rng.below(4) == 0).then(|| 1 + rng.below(VALUES - 1));
        let unsettled = (rng.below(4) == 0).then(|| rng.below(VALUES));
        let mut bounds = Bounds::new()
            .depth(3 + rng.below(3) as u32)
            .faults(rng.below(3) as u32);
        if rng.below(2) == 0 {
            bounds = bounds.orders(rng.below(3) as u32);
        }
        if rng.below(2) == 0 {
            bounds = bounds.repeats_allowed();
        }
        Self {
            ops,
            bad,
            unsettled,
            bounds,
        }
    }
}

/// The value, and the chooser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramWorld {
    pub chooser: Chooser,
    pub value: u64,
}

impl Scenario for Program {
    type World = ProgramWorld;

    fn build(&self, chooser: Chooser) -> ProgramWorld {
        ProgramWorld { chooser, value: 0 }
    }

    fn chooser<'w>(&self, world: &'w ProgramWorld) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut ProgramWorld) -> &'w mut Chooser {
        &mut world.chooser
    }

    fn step(&self, world: &mut ProgramWorld) -> Stepped {
        let op = &self.ops[world.value as usize];
        let mut sum = op.add;
        for draw in &op.draws {
            sum += draw.weight * world.chooser.below(draw.kind, draw.n);
        }
        if let Some(weight) = op.fault {
            sum += weight * u64::from(world.chooser.chance(GLITCH, 500_000));
        }
        world.value = sum % VALUES;
        if op.ends_at == Some(world.value) {
            Stepped::Ended
        } else {
            Stepped::Going
        }
    }

    fn digest(&self, world: &ProgramWorld, d: &mut Digester) {
        d.add(&world.value);
        world.chooser.digest(d);
    }

    fn same(&self, a: &ProgramWorld, b: &ProgramWorld) -> Option<bool> {
        Some(a.value == b.value && a.chooser.same(&b.chooser))
    }

    fn seen(&self, world: &ProgramWorld) -> Seen {
        let seen = Seen::new().settled(self.unsettled != Some(world.value));
        if self.bad == Some(world.value) {
            seen.broken(0)
        } else {
            seen
        }
    }

    fn invariants(&self) -> &'static [&'static str] {
        &["the value is never the bad one"]
    }

    fn bounds(&self) -> Bounds {
        self.bounds
    }
}

// SAFETY: a value and a chooser, stepped in place; the steps read the
// program and keep nothing of it.
unsafe impl KeptInArena for Program {}
