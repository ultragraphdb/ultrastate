// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its `follow`),
// Apache-2.0.

//! A list of answers followed on past its end, for the merge audit by
//! behaviour.

use crate::utils::world_fns::{digest_of, panic_message, script_of, step_caught};
use crate::{Chooser, Scenario, Seen, Stepped};

/// What a list followed on did: the digest of its merge point; each quiet
/// point past it, its digest and what was seen there; and the message of
/// the step that panicked, if one did, which ends the list.
pub(crate) type Followed = (u128, Vec<(u128, Seen)>, Option<String>);

/// Run `prefix` on a fresh world, then `count` quiet points past the last
/// one it reaches before it asks a decision past `prefix` (its merge
/// point). Past `prefix` each decision is answered from the sequence
/// `seed` gives, or 0. The bound on depth is not applied to what follows
/// the merge: two lists merged at one point may have taken different
/// numbers of steps to get there, and are compared on what follows it.
pub(crate) fn follow<S: Scenario>(
    scenario: &S,
    prefix: &[u16],
    seed: Option<u64>,
    count: u32,
) -> Followed {
    let bounds = scenario.bounds();
    let script = bounds.script(prefix);
    let script = match seed {
        Some(seed) => script.beyond(seed),
        None => script,
    };
    let mut world = scenario.build(Chooser::scripted(script));
    let mut merge = digest_of(scenario, &world);
    let mut after = Vec::new();
    let most = u64::from(bounds.depth_max()) + u64::from(count);
    let mut steps = 0u64;
    while after.len() < count as usize && steps < most {
        let stepped = match step_caught(scenario, &mut world) {
            Ok(stepped) => stepped,
            Err(payload) => return (merge, after, Some(panic_message(payload.as_ref()))),
        };
        steps += 1;
        let point = (digest_of(scenario, &world), scenario.seen(&world));
        let within = script_of(scenario, &world).is_some_and(|s| s.past() == 0 && !s.overrun());
        if within {
            merge = point.0;
        } else {
            after.push(point);
        }
        if stepped == Stepped::Ended {
            break;
        }
    }
    (merge, after, None)
}
