// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Level 2: one call to the system fails, at any moment, whether or not it did its work.

use crate::utils_tests::{Allowed, Exploration, Root, Strike};
use paxos_single::PRIEST;
use std::collections::{BTreeMap, HashSet};
use std::time::Duration;

/// What stores the node, for each node: the making of the record, the start, and these events. The
/// others change no field that must survive, so no call can fail during them. Node 2 owns no ballot,
/// and so begins none and decides none.
const LEADS: &[&str] = &[
    "BeginBallot",
    "NextBallot",
    "Succeed",
    "Success",
    "TryNewBallot",
    "to create",
    "to start",
];
const FOLLOWS: &[&str] = &[
    "BeginBallot",
    "NextBallot",
    "Success",
    "to create",
    "to start",
];

/// The calls to the system in a store, and in a start or the making of a record.
const STORE: usize = 6;
const START: usize = 10;

#[test]
fn level_2_the_program_keeps_the_rules_if_one_call_fails() {
    for (me, storing) in PRIEST.into_iter().zip([LEADS, LEADS, FOLLOWS]) {
        let allowed = Allowed {
            events: 1,
            exits: 1,
            time: Duration::from_secs(600),
        };
        let all = Exploration::of(me, Root::new_machine(true), allowed);
        let all = all.unwrap_or_else(|broken| panic!("{broken}"));
        println!("level 2, node {me}: {all}");

        let mut struck: BTreeMap<&str, HashSet<Strike>> = BTreeMap::new();
        for (doing, strike) in all.strikes {
            let _new: bool = struck.entry(doing).or_default().insert(strike);
        }
        let names: Vec<&str> = struck.keys().copied().collect();
        assert_eq!(names, storing);
        for (doing, strikes) in struck {
            // Each call failed, once with its work done and once without.
            let calls = if doing.starts_with("to ") {
                START
            } else {
                STORE
            };
            assert_eq!(strikes.len(), 2 * calls, "{doing}");
        }
    }
}
