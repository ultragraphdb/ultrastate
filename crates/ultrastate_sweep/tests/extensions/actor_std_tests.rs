// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A script of messages and the unit type as actors.

use ultrastate_sweep::{Actor, ActorModel, Expectation, Id, Model, Out, StateRecorder};

#[test]
fn vec_can_serve_as_actor() {
    let (recorder, accessor) = StateRecorder::new_with_accessor();
    let checker = ActorModel::new((), ())
        .actor(vec![(Id::from(1_usize), 'A'), (Id::from(1_usize), 'B')])
        .actor(vec![(Id::from(0_usize), 'C'), (Id::from(0_usize), 'D')])
        .property(Expectation::Always, "", |_, _| true)
        .checker()
        .visitor(recorder)
        .spawn_bfs()
        .join();
    assert_eq!(checker.outcome().unwrap().states(), 7);
    let mut messages_by_state: Vec<Vec<char>> = accessor()
        .into_iter()
        .map(|s| {
            let mut messages: Vec<_> = s.network().iter_deliverable().map(|e| **e.msg()).collect();
            messages.sort_unstable();
            messages
        })
        .collect();
    messages_by_state.sort_by(|x, y| x.len().cmp(&y.len()).then_with(|| x.cmp(y)));
    assert_eq!(
        messages_by_state,
        [
            vec!['A', 'C'],
            vec!['A', 'B', 'C'],
            vec!['A', 'C', 'D'],
            vec!['A', 'B', 'C', 'D'],
            vec!['A', 'B', 'C', 'D'],
            vec!['A', 'B', 'C', 'D'],
            vec!['A', 'B', 'C', 'D'],
        ]
    );
}

#[test]
fn an_empty_script_sends_nothing() {
    let mut out = Out::new();
    let state = Vec::<(Id, char)>::new().on_start(Id::from(0_usize), &None, &mut out);
    assert_eq!(state, 0);
    assert!(out.is_empty());
    assert_eq!(Vec::<(Id, char)>::new().name(), "");
}

#[test]
fn the_unit_actor_does_nothing() {
    let checker = ActorModel::new((), ())
        .actor(())
        .actor(())
        .property(Expectation::Always, "true", |_, _| true)
        .checker()
        .spawn_bfs()
        .join();
    assert_eq!(checker.outcome().unwrap().states(), 1);
}
