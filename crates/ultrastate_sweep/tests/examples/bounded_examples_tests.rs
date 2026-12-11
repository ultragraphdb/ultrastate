// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The examples whose state spaces have no end (timers, interaction,
//! last-writer-wins register, Raft): a run ends at its depth bound and
//! names it, with no counterexample within it; and their command lines.

#[path = "../../examples/interaction.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod interaction;

#[path = "../../examples/lww-register.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod lww_register;

#[path = "../../examples/raft.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod raft;

#[path = "../../examples/timers.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod timers;

use std::hash::Hash;
use ultrastate_sweep::{Bound, Checker, Model, Network, SweepError};

/// That `checker` ended at the depth bound `depth`, with no discovery of
/// the properties named `safe`.
fn ends_at_depth<M: Model>(checker: &Checker<M>, depth: usize, safe: &[&'static str])
where
    M::State: Hash + Clone,
    M::Action: Clone,
{
    match checker.outcome() {
        Err(SweepError::Bounded {
            bound: Bound::Depth(at),
            receipt,
        }) => {
            assert_eq!(at, depth);
            assert_eq!(receipt.depth(), depth);
        }
        other => panic!("expected the depth bound, got {other:?}"),
    }
    for name in safe {
        assert!(checker.discovery(name).is_none(), "{name}");
    }
}

#[test]
fn timers_end_at_the_depth_bound() {
    let checker = timers::PingerModelCfg {
        server_count: 3,
        network: Network::new_unordered_nonduplicating([]),
    }
    .into_model()
    .checker()
    .max_depth(4)
    .spawn_bfs()
    .join();
    ends_at_depth(&checker, 4, &["true"]);
    timers::run(&["check".to_owned(), "3".to_owned(), "ordered".to_owned()]);
    timers::run(&[]);
}

#[test]
fn interaction_ends_at_the_depth_bound() {
    let checker = interaction::checked_model()
        .checker()
        .max_depth(8)
        .spawn_bfs()
        .join();
    ends_at_depth(&checker, 8, &[]);
    interaction::run(&["check".to_owned(), "6".to_owned()]);
    interaction::run(&[]);
}

#[test]
fn lww_register_ends_at_the_depth_bound() {
    let checker = lww_register::build_checker(2)
        .max_depth(4)
        .spawn_dfs()
        .join();
    ends_at_depth(&checker, 4, &["eventually consistent"]);
    lww_register::run(&["check".to_owned(), "2".to_owned(), "3".to_owned()]);
    lww_register::run(&[]);
}

#[test]
fn raft_ends_at_the_depth_bound() {
    let checker = raft::RaftModelCfg {
        server_count: 3,
        network: Network::new_unordered_nonduplicating([]),
    }
    .into_model()
    .checker()
    .max_depth(6)
    .spawn_bfs()
    .join();
    ends_at_depth(&checker, 6, &["Election Safety", "State Machine Safety"]);
    raft::run(&["check".to_owned(), "3".to_owned(), "4".to_owned()]);
    raft::run(&[]);
}
