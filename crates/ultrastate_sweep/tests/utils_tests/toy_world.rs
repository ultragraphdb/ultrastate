// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the toy of its explorer's tests),
// Apache-2.0.

//! A toy world: a counter that each step adds 1, 2 or 3 to, as its chooser
//! picks, until it reaches its goal. Each knob of the toy is a fault the
//! explorer must catch.

use ultrastate_sweep::{
    Bounds, Chooser, Digest, Digester, Fault, KeptInArena, Kind, Scenario, Seen, Stepped,
};

/// A fault the toy may fire: it adds ten to the count.
pub const LEAP: Fault = Fault::new("leap");

/// How the toy's worlds are compared on a first merge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compared {
    /// Whole, field by field.
    Whole,
    /// By what they do next: `same` gives `None`.
    ByBehaviour,
    /// Not at all: `same` says they are always the same.
    Blindly,
}

/// The toy and its knobs.
#[derive(Clone, Copy, Debug)]
pub struct Toy {
    pub goal: u32,
    /// An invariant: the count never equals this.
    pub never: Option<u32>,
    /// The toy never settles.
    pub stuck: bool,
    /// The count wraps at three and never ends.
    pub wraps: bool,
    /// The count never ends.
    pub endless: bool,
    /// A parity that changes later steps and is left out of the digest.
    pub hidden: bool,
    /// Like `hidden`, but the parity changes only steps that add 3: a
    /// run that answers 0 throughout never shows it.
    pub shy: bool,
    /// The digest folds half the count: two counts share each digest.
    pub collide: bool,
    /// A case no run reaches.
    pub unreachable_case: bool,
    /// A step that brings the count to this panics.
    pub panics_at: Option<u32>,
    /// Each step may fire the fault [`LEAP`].
    pub leaps: bool,
    pub compared: Compared,
    pub bounds: Bounds,
}

impl Toy {
    pub fn new(goal: u32) -> Self {
        Self {
            goal,
            never: None,
            stuck: false,
            wraps: false,
            endless: false,
            hidden: false,
            shy: false,
            collide: false,
            unreachable_case: false,
            panics_at: None,
            leaps: false,
            compared: Compared::Whole,
            bounds: Bounds::new().faults(0),
        }
    }
}

/// The toy's world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Count {
    pub chooser: Chooser,
    pub value: u32,
    /// How many times 2 was added.
    pub twos: u32,
    /// How many leaps fired.
    pub leaps: u32,
}

impl Scenario for Toy {
    type World = Count;

    fn build(&self, chooser: Chooser) -> Count {
        Count {
            chooser,
            value: 0,
            twos: 0,
            leaps: 0,
        }
    }

    fn chooser<'w>(&self, world: &'w Count) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut Count) -> &'w mut Chooser {
        &mut world.chooser
    }

    fn step(&self, world: &mut Count) -> Stepped {
        let add = 1 + world.chooser.below(Kind::Pick, 3) as u32;
        let odd = world.twos % 2 == 1;
        let extra = u32::from(odd && (self.hidden || (self.shy && add == 3)));
        if self.leaps && world.chooser.chance(LEAP, 100_000) {
            world.leaps += 1;
            world.value += 10;
        }
        world.twos += u32::from(add == 2);
        world.value += add + extra;
        if self.panics_at == Some(world.value) {
            panic!("the count reached {}", world.value);
        }
        if self.wraps {
            world.value %= 3;
        }
        if world.value >= self.goal && !self.wraps && !self.endless {
            Stepped::Ended
        } else {
            Stepped::Going
        }
    }

    fn digest(&self, world: &Count, d: &mut Digester) {
        if self.collide {
            d.add(&(world.value / 2));
        } else {
            d.add(&world.value);
        }
        if !self.hidden && !self.shy {
            d.add(&(world.twos % 2));
        }
        d.add(&world.leaps);
        world.chooser.digest(d);
    }

    fn same(&self, a: &Count, b: &Count) -> Option<bool> {
        match self.compared {
            Compared::Whole => Some(
                a.value == b.value
                    && a.twos % 2 == b.twos % 2
                    && a.leaps == b.leaps
                    && a.chooser.same(&b.chooser),
            ),
            Compared::ByBehaviour => None,
            Compared::Blindly => Some(true),
        }
    }

    fn seen(&self, world: &Count) -> Seen {
        let mut seen = Seen::new().settled(!self.stuck);
        if self.never == Some(world.value) {
            seen = seen.broken(0);
        }
        if world.leaps > self.bounds.fault_budget() {
            seen = seen.broken(1);
        }
        if world.value == 2 {
            seen = seen.reached(0);
        }
        if self.unreachable_case && world.value == 1_000 {
            seen = seen.reached(1);
        }
        seen
    }

    fn invariants(&self) -> &'static [&'static str] {
        &[
            "the count is never the forbidden value",
            "no more leaps than the fault budget",
        ]
    }

    fn cases(&self) -> &'static [&'static str] {
        if self.unreachable_case {
            &["the count is 2", "the count is 1000"]
        } else {
            &["the count is 2"]
        }
    }

    fn bounds(&self) -> Bounds {
        self.bounds
    }
}

// SAFETY: a count's world is a few integers and its chooser, all built and
// stepped in place; its steps print nothing and touch nothing outside it
// (a panic's message is allocated outside the arena), and its digest,
// comparison and what it shows change nothing.
unsafe impl KeptInArena for Toy {}
