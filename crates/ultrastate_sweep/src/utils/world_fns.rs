// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! The properties every exploration of a world has, and what the walk and
//! the replays ask of a world.

pub(crate) use crate::utils::panic_message::panic_message;
use crate::{Decision, Digester, Scenario, Script, Seen, Stepped};
use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// No step that returns [`Stepped::Going`] leaves the world at the digest
/// of a quiet point the run passed, the run's start among them. A step
/// that returns [`Stepped::Ended`] ends the run and is never a repeat. Not
/// checked when the bounds allow repeats ([`Bounds::repeats_allowed`](crate::Bounds::repeats_allowed)).
pub const NO_CYCLE: &str = "never comes back to a quiet point it passed";
/// A run ends with everything it started finished.
pub const SETTLED: &str = "ends with everything it started finished";
/// No step panics.
pub const PANICKED: &str = "no step panics";

/// The digest of `world`.
pub(crate) fn digest_of<S: Scenario>(scenario: &S, world: &S::World) -> u128 {
    let mut d = Digester::new();
    scenario.digest(world, &mut d);
    d.digest()
}

/// One step of `world`, or what it panicked with.
pub(crate) fn step_caught<S: Scenario>(
    scenario: &S,
    world: &mut S::World,
) -> Result<Stepped, Box<dyn Any + Send>> {
    catch_unwind(AssertUnwindSafe(|| scenario.step(world)))
}

/// The script of `world`'s chooser, when it is scripted.
pub(crate) fn script_of<'w, S: Scenario>(scenario: &S, world: &'w S::World) -> Option<&'w Script> {
    scenario.chooser(world).script()
}

/// Why a world just built does not suit the explorer: its chooser is not
/// scripted, or its build asked a decision.
pub(crate) fn misbuilt<S: Scenario>(scenario: &S, world: &S::World) -> Option<&'static str> {
    match script_of(scenario, world) {
        None => Some("its chooser is not the scripted one it was built with"),
        Some(script) if !script.asked().is_empty() || script.overrun() => {
            Some("its build asked the chooser a decision")
        }
        Some(_) => None,
    }
}

/// The key of a state: the digest of the last quiet point, the answers
/// given since, the decision asked next, and what was seen since the last
/// answer. Two states with one key behave alike, whatever list reached
/// them.
pub(crate) fn state_key(quiet: u128, since: &[u16], next: Option<Decision>, seen: Seen) -> u128 {
    let mut d = Digester::new();
    d.add(&quiet);
    d.add(since);
    d.add(&next);
    d.add(&seen);
    d.digest()
}
