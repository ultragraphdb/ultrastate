// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its `shortest`),
// Apache-2.0.

//! The shortest list of answers that breaks what the walk found broken.

use crate::utils::broke::Broke;
use crate::utils::replay::replay_state;
use crate::Scenario;
use std::collections::{HashMap, VecDeque};

/// The shortest list of answers whose state breaks as `broke`: lists in
/// order of length, each replayed on a fresh world, states merged by key
/// as the walk merges them; `found`, the list the walk found, when no
/// shorter one turns up.
pub(crate) fn shortest<S: Scenario>(scenario: &S, broke: Broke, found: Vec<u16>) -> Vec<u16> {
    let depth = scenario.bounds().depth_max();
    let mut lists = VecDeque::from([Vec::new()]);
    let mut visited: HashMap<u128, u32> = HashMap::new();
    while let Some(list) = lists.pop_front() {
        if list.len() >= found.len() {
            break;
        }
        let state = replay_state(scenario, &list);
        match state.broke() {
            Some(b) if b == broke => return list,
            Some(_) => continue,
            None => {}
        }
        let left = depth.saturating_sub(state.steps);
        match visited.get_mut(&state.key()) {
            Some(had) if *had >= left => continue,
            Some(had) => *had = left,
            None => {
                let _: Option<u32> = visited.insert(state.key(), left);
            }
        }
        if let Some(decision) = state.next {
            for answer in 0..decision.answers() {
                let mut longer = list.clone();
                longer.push(answer);
                lists.push_back(longer);
            }
        }
    }
    found
}
