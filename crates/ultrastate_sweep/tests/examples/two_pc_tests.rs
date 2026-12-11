// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The two-phase commit example: its state counts, its properties, and its
//! command line.

#[path = "../../examples/2pc.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod two_pc;

use two_pc::TwoPhaseSys;
use ultrastate_sweep::Model;

#[test]
fn can_model_2pc() {
    // A very small state space, breadth first.
    let checker = TwoPhaseSys { rms: 0..3 }.checker().spawn_bfs().join();
    assert_eq!(checker.assert_properties().unwrap().states(), 288);

    // A slightly larger one, depth first.
    let larger = TwoPhaseSys { rms: 0..5 }.checker().spawn_dfs().join();
    assert_eq!(larger.assert_properties().unwrap().states(), 8_832);

    // The larger one again, with symmetry reduction.
    let reduced = TwoPhaseSys { rms: 0..5 }
        .checker()
        .symmetry()
        .spawn_dfs()
        .join();
    assert_eq!(reduced.assert_properties().unwrap().states(), 665);
}

#[test]
fn runs_from_the_command_line() {
    two_pc::run(&["check".to_owned(), "2".to_owned()]);
    two_pc::run(&["check-sym".to_owned(), "2".to_owned()]);
    two_pc::run(&[]);
}
