// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Level 1: the program on a disk that works, with crashes at any moment.

use crate::utils_tests::{Allowed, Exploration, Root, Rule, SimNodeIo};
use paxos_single::PRIEST;
use std::collections::HashSet;
use std::time::Duration;

/// The states in which each node waits for an event: as many as level 0 has counted.
const RESTING: [usize; 3] = [761, 1_375, 25];

fn explore(me: i32, exits: u32) -> Exploration {
    let allowed = Allowed::new(1, exits, Duration::from_secs(600));
    let all = Exploration::of(me, Root::new_machine(false), allowed);
    let all = all.unwrap_or_else(|broken| panic!("{broken}"));
    println!("level 1, node {me}, {exits} exits in a row: {all}");
    all
}

/// The process may end twice in a row, without a power loss or a rest between. The second end leads to
/// no root that one end does not lead to.
#[test]
fn level_1_the_program_keeps_the_rules_whenever_it_is_cut_off() {
    for (me, resting) in PRIEST.into_iter().zip(RESTING) {
        let twice = explore(me, 2);
        let waits = twice.roots.iter().filter(|root| root.is_resting());
        assert_eq!(waits.count(), resting);
        assert!(twice.strikes.is_empty());
        assert_eq!(explore(me, 1).roots, twice.roots);
    }
}

/// Every piece begins at a machine built anew. One that goes on instead, for a second event, comes to
/// the same roots and breaks no rule.
#[test]
fn level_1_a_machine_built_anew_is_as_good_as_one_that_goes_on() {
    const EVERY: usize = 40;
    for me in PRIEST {
        let all = explore(me, 1);
        let mut resting: Vec<&Root> = all.roots.iter().filter(|root| root.is_resting()).collect();
        resting.sort_by_cached_key(|root| format!("{root:?}"));
        let some: Vec<Root> = resting.into_iter().step_by(EVERY).cloned().collect();
        let going_on = Allowed::new(2, 1, Duration::from_secs(600));
        let mut pairs = Exploration::default();
        let reached = pairs
            .layer(me, &some, going_on)
            .unwrap_or_else(|e| panic!("{e}"));
        let new: HashSet<&Root> = reached.roots.difference(&all.roots).collect();
        assert!(new.is_empty(), "{new:?}");
        println!(
            "from {} roots, two events each: {} states",
            some.len(),
            pairs.states
        );
    }
}

/// A disk with room for one unsynced change of a kind makes the older of two durable: the making of the
/// record creates the new record and renames it before the directory is synced, and a start after an
/// end of the process writes the new record a second time before a sync. No power loss can undo such a
/// change, so the exploration fails instead of leaving out the runs that lose it.
#[test]
fn level_1_a_disk_without_room_for_unsynced_changes_fails_the_exploration() {
    let rule = Rule::TEXTS[Rule::Room.index()];
    for disk in [
        SimNodeIo::DISK.with_dir_log_entries(1),
        SimNodeIo::DISK.with_write_log_entries(1),
    ] {
        let allowed = Allowed {
            disk,
            ..Allowed::new(1, 1, Duration::from_secs(600))
        };
        let broken = Exploration::of(0, Root::new_machine(false), allowed).unwrap_err();
        assert!(
            broken.starts_with(&format!("\"{rule}\" broken")),
            "{broken}"
        );
    }
}
