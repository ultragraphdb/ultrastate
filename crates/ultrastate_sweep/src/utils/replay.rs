// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its replay),
// Apache-2.0.

//! A list of answers replayed on a fresh world with a scripted chooser, as
//! an ordinary test does.

use crate::utils::world_fns::{digest_of, misbuilt, panic_message, script_of, step_caught};
use crate::utils::world_state::WorldState;
use crate::{Chooser, Replayed, Scenario, Seen, Stepped};

/// Replay `answers` on a fresh world of `scenario`, with a scripted
/// chooser and no explorer: the properties the state they lead to breaks,
/// as an ordinary test checks a list an exploration failed with.
pub fn replay<S: Scenario>(scenario: &S, answers: &[u16]) -> Replayed {
    Replayed::new(scenario, replay_state(scenario, answers))
}

/// The state `answers` leads to.
///
/// The world is stepped until it asks a decision past the end of
/// `answers`, ends, breaks an invariant, goes on to the digest of a quiet
/// point it passed (unless the bounds allow repeats), reaches its bound on
/// depth, or panics. A step that ends the run is never a repeat. What is seen at quiet
/// points after the last answer belongs to this state; what is seen before
/// it, to the states before it.
pub(crate) fn replay_state<S: Scenario>(scenario: &S, answers: &[u16]) -> WorldState {
    let bounds = scenario.bounds();
    let mut world = scenario.build(Chooser::scripted(bounds.script(answers)));
    let quiet = digest_of(scenario, &world);
    let mut state = WorldState {
        quiet,
        since: Vec::new(),
        next: None,
        seen: if answers.is_empty() {
            scenario.seen(&world)
        } else {
            Seen::new()
        },
        steps: 0,
        used: 0,
        panic: None,
        mismatch: misbuilt(scenario, &world).map(str::to_owned),
    };
    let mut quiets = vec![quiet];
    loop {
        if state.mismatch.is_some() || state.seen.broken_bits() != 0 {
            return state;
        }
        if state.steps >= bounds.depth_max() {
            state.seen = state.seen.cut_off();
            return state;
        }
        let stepped = step_caught(scenario, &mut world);
        let Some(script) = script_of(scenario, &world) else {
            state.mismatch = Some("its chooser is no longer scripted".to_owned());
            return state;
        };
        if let Some(at) = script.departed() {
            state.mismatch = Some(format!("answer {at} is out of range for its decision"));
            return state;
        }
        let stepped = match stepped {
            Ok(stepped) => stepped,
            Err(payload) => {
                state.panic = Some(panic_message(payload.as_ref()));
                return state;
            }
        };
        if script.overrun() {
            state.next = script.next();
            state.since = answers[state.used..].to_vec();
            return state;
        }
        state.steps += 1;
        state.used = script.used();
        let here = digest_of(scenario, &world);
        if state.used == answers.len() {
            state.seen = state.seen.then(scenario.seen(&world));
        }
        state.quiet = here;
        if stepped == Stepped::Ended {
            return state;
        }
        if !bounds.allows_repeats() && quiets.contains(&here) {
            state.seen = state.seen.cycled();
            return state;
        }
        quiets.push(here);
    }
}

/// The world `answers` leads to in exactly `steps` steps, each answer used;
/// how the run differs when it does not.
pub(crate) fn replay_to<S: Scenario>(
    scenario: &S,
    answers: &[u16],
    steps: u32,
) -> Result<S::World, String> {
    let mut world = scenario.build(Chooser::scripted(scenario.bounds().script(answers)));
    if let Some(why) = misbuilt(scenario, &world) {
        return Err(why.to_owned());
    }
    for step in 1..=steps {
        let stepped = step_caught(scenario, &mut world).map_err(|payload| {
            format!("step {step} panicked: {}", panic_message(payload.as_ref()))
        })?;
        let script = script_of(scenario, &world).ok_or("its chooser is no longer scripted")?;
        if script.overrun() || script.departed().is_some() {
            return Err(format!("step {step} asked other decisions"));
        }
        if stepped == Stepped::Ended && step < steps {
            return Err(format!("the run ended after {step} of {steps} steps"));
        }
    }
    let used = script_of(scenario, &world).map_or(0, |s| s.used());
    if used != answers.len() {
        return Err(format!("it used {used} of its {} answers", answers.len()));
    }
    Ok(world)
}
