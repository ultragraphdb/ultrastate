// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The increment-with-lock example: the lock keeps the count right, and
//! symmetry reduction merges states; a lock taken while held is found; and
//! its command line.

#[path = "../../examples/increment_lock.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod increment_lock;

use increment_lock::{Action, State};
use ultrastate_sweep::{DiscoveryClassification, Model, SweepError};

#[test]
fn the_lock_keeps_the_count() {
    let checker = State::new(3).checker().spawn_bfs().join();
    let full = checker.assert_properties().unwrap().states();
    let reduced_checker = State::new(3).checker().symmetry().spawn_dfs().join();
    let reduced = reduced_checker.assert_properties().unwrap().states();
    assert_eq!((full, reduced), (61, 13));
}

#[test]
fn a_lock_taken_while_held_is_found_to_break_mutual_exclusion() {
    let checker = State::new(3)
        .ignoring_the_lock()
        .checker()
        .spawn_bfs()
        .join();
    assert!(matches!(
        checker.assert_no_discovery("mutex"),
        Err(SweepError::Discovered {
            property: "mutex",
            classification: DiscoveryClassification::Counterexample,
            ..
        })
    ));
    // The shortest: two threads take the lock, one after the other.
    let shortest = [Action::Lock(0), Action::Lock(1)];
    assert_eq!(checker.discovery("mutex").unwrap().into_actions(), shortest);
    checker.assert_discovery("mutex", &shortest).unwrap();
}

#[test]
fn runs_from_the_command_line() {
    increment_lock::run(&["check".to_owned(), "2".to_owned()]);
    increment_lock::run(&["check-sym".to_owned(), "2".to_owned()]);
    increment_lock::run(&[]);
}
