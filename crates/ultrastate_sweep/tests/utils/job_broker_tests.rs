// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The market through which the checker's threads share their frontier:
//! the threads asked for take part, and a frontier narrower than the
//! threads waiting is kept whole.

use crate::utils_tests::ladder::Ladder;
use crate::utils_tests::tree::Tree;
use ultrastate_sweep::Model;

#[test]
fn the_threads_asked_for_share_the_frontier() {
    // A thread expands a block of states before it shares its frontier with
    // the threads waiting, one share for each and one kept; a tree of
    // 100,000 states is many blocks. Of two threads, the second takes part
    // only by the share of the one waiting.
    for (threads, bfs) in [(2, true), (2, false), (4, true), (4, false)] {
        let builder = Tree::new(100_000).checker().threads(threads);
        let checker = if bfs {
            builder.spawn_bfs().join()
        } else {
            builder.spawn_dfs().join()
        };
        assert_eq!(checker.assert_properties().unwrap().states(), 100_000);
        let names = checker.model().threads.lock().unwrap().clone();
        let run = format!("{threads} threads, breadth first {bfs}: {names:?}");
        assert!(names.len() > 1, "{run}");
        assert!(names.iter().all(|name| name.starts_with("sweep-")), "{run}");
    }
}

#[test]
fn a_frontier_narrower_than_the_threads_waiting_is_kept() {
    // Breadth first, the ladder's frontier holds two states while three
    // threads wait for a share: each share would be empty, and none is
    // made.
    let checker = Ladder { rungs: 5_000 }
        .checker()
        .threads(4)
        .spawn_bfs()
        .join();
    let receipt = checker.assert_properties().unwrap();
    assert_eq!(receipt.states(), 2 * 5_000 - 1);
    assert_eq!(receipt.depth(), 5_000 - 1);
}
