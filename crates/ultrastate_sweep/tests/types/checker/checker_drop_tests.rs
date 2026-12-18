// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A panic of any payload fails the run, and a run dropped before its join stops.

use crate::utils_tests::endless::Endless;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use ultrastate_sweep::{Model, SweepError};

/// A model that panics on its first step, with a payload of `kind`.
struct Panics {
    kind: u8,
}

impl Model for Panics {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        vec![0]
    }

    fn actions(&self, _state: &u8, actions: &mut Vec<u8>) {
        actions.push(1);
    }

    fn next_state(&self, _state: &u8, _action: u8) -> Option<u8> {
        match self.kind {
            0 => panic!("formatted {}", self.kind),
            _ => std::panic::panic_any(self.kind),
        }
    }
}

#[test]
fn a_panic_with_any_payload_fails_the_run() {
    let checker = Panics { kind: 0 }.checker().spawn_bfs().join();
    assert_eq!(
        checker.outcome(),
        Err(SweepError::Panicked {
            message: "formatted 0".to_owned()
        })
    );
    let any_payload = Panics { kind: 1 }.checker().spawn_dfs().join();
    assert_eq!(
        any_payload.outcome(),
        Err(SweepError::Panicked {
            message: "a panic without a message".to_owned()
        })
    );
}

/// The expansions an observer counts while a run of `Endless`, dropped after 20 ms, may go on:
/// the count after the drop and settled, and the count 100 ms later.
fn expansions_after_a_drop(depth_first: bool) -> (usize, usize) {
    let expanded = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&expanded);
    let builder = Endless
        .checker()
        .threads(2)
        .observer(move |_: &(u64, u64), _: &[bool]| {
            let _: usize = counted.fetch_add(1, Ordering::Relaxed);
        });
    let checker = if depth_first {
        builder.spawn_dfs()
    } else {
        builder.spawn_bfs()
    };
    std::thread::sleep(Duration::from_millis(20));
    assert!(
        !checker.is_done(),
        "a run without bound goes on until dropped"
    );
    drop(checker);
    std::thread::sleep(Duration::from_millis(50));
    let settled = expanded.load(Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(100));
    (settled, expanded.load(Ordering::Relaxed))
}

#[test]
fn a_run_dropped_before_its_join_stops_expanding() {
    for depth_first in [false, true] {
        let (settled, later) = expansions_after_a_drop(depth_first);
        assert!(settled > 0, "the run expanded states before the drop");
        assert_eq!(later, settled, "depth first {depth_first}");
    }
}
