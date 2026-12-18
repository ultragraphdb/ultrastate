// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Paths replayed from indices or actions, and written as indices.

use crate::utils_tests::dials::{Dials, Turn};
use crate::utils_tests::grid::{Grid, Move};
use std::sync::atomic::{AtomicU8, Ordering};
use ultrastate_sweep::{Model, Path, Property, SweepError};

/// The message of a replay error, or a panic for anything else.
fn message<T: std::fmt::Debug>(replayed: Result<T, SweepError>) -> String {
    match replayed {
        Err(SweepError::Replay { message }) => message,
        other => panic!("expected a replay error, got {other:?}"),
    }
}

#[test]
fn indices_name_an_initial_state_then_actions() {
    let model = Dials { goal: None };
    let path = Path::from_action_indices(&model, &[0, 0, 0, 1]).unwrap();
    assert_eq!(path.last_state(), &(2, 1));
    assert_eq!(path.encode(&model).unwrap(), "0/0/0/1");
    assert_eq!(
        path.into_actions(),
        vec![Turn::Left, Turn::Left, Turn::Right]
    );
    let alone = Path::from_action_indices(&model, &[0]).unwrap();
    assert_eq!(alone, Path::new(Vec::new(), (0, 0)));
}

#[test]
fn an_action_without_next_state_leaves_the_state_as_it_is() {
    let path = Path::from_action_indices(&Grid { side: 1 }, &[0, 2, 0]).unwrap();
    assert_eq!(path.clone().into_states(), vec![(0, 0), (0, 0), (1, 0)]);
    assert_eq!(path.into_actions(), vec![Move::Wait, Move::Right]);
}

#[test]
fn indices_that_name_no_initial_state_do_not_replay() {
    let model = Dials { goal: None };
    let unknown = message(Path::from_action_indices(&model, &[999]));
    assert!(unknown.contains("index 999"), "{unknown}");
    let empty = message(Path::from_action_indices(&model, &[]));
    assert!(empty.contains("no index"), "{empty}");
}

#[test]
fn an_index_that_names_no_action_does_not_replay() {
    let model = Dials { goal: None };
    let error = message(Path::from_action_indices(&model, &[0, 1, 999]));
    assert!(
        error.contains("after 2 step(s) offers 2 actions, none of index 999"),
        "{error}"
    );
}

#[test]
fn actions_replay_from_an_initial_state_where_offered_and_leading_on() {
    let model = Grid { side: 1 };
    let path = Path::from_actions(&model, (0, 0), &[Move::Right, Move::Up]).unwrap();
    assert_eq!(path.clone().into_states(), vec![(0, 0), (1, 0), (1, 1)]);
    assert_eq!(
        Path::from_actions(&model, (1, 1), &[]),
        None,
        "no initial state"
    );
    assert_eq!(
        Path::from_actions(&model, (0, 0), &[Move::Wait]),
        None,
        "no next state"
    );
    assert_eq!(
        Path::from_actions(&model, (0, 0), &[]),
        Some(Path::new(Vec::new(), (0, 0)))
    );
}

#[test]
fn a_path_the_model_does_not_take_cannot_be_written_as_indices() {
    let model = Grid { side: 1 };
    let taken = Path::new(vec![((0, 0), Move::Up)], (0, 1));
    assert_eq!(taken.encode(&model).unwrap(), "0/1");
    assert_eq!(
        Path::<_, Move>::new(Vec::new(), (0, 0))
            .encode(&model)
            .unwrap(),
        "0"
    );
    let elsewhere = Path::<_, Move>::new(Vec::new(), (1, 1));
    assert_eq!(
        message(elsewhere.encode(&model)),
        "the first state is no initial state"
    );
    let foreign = Path::new(vec![((0, 0), Move::Right), ((1, 0), Move::Right)], (2, 0));
    assert_eq!(
        message(foreign.encode(&GridOfOne)),
        "action 2 is not offered"
    );
}

/// A grid of side 1 that offers no action at its right edge.
struct GridOfOne;

impl Model for GridOfOne {
    type State = (u8, u8);
    type Action = Move;

    fn init_states(&self) -> Vec<(u8, u8)> {
        vec![(0, 0)]
    }

    fn actions(&self, state: &(u8, u8), actions: &mut Vec<Move>) {
        if state.0 == 0 {
            actions.push(Move::Right);
        }
    }

    fn next_state(&self, state: &(u8, u8), _: Move) -> Option<(u8, u8)> {
        Some((state.0 + 1, state.1))
    }
}

/// A model whose one action, offered at 0, leads to a later state each time it is taken. Every
/// state but 0 offers nothing, so only the state a replay ends at tells it from the run.
#[derive(Default)]
struct Drifting {
    taken: AtomicU8,
}

impl Model for Drifting {
    type State = u8;
    type Action = ();

    fn init_states(&self) -> Vec<u8> {
        vec![0]
    }

    fn actions(&self, state: &u8, actions: &mut Vec<()>) {
        if *state == 0 {
            actions.push(());
        }
    }

    fn next_state(&self, _: &u8, (): ()) -> Option<u8> {
        Some(self.taken.fetch_add(1, Ordering::Relaxed) + 1)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::sometimes("at 1", |_, s| *s == 1)]
    }
}

#[test]
pub fn a_discovery_that_replays_to_another_state_fails_the_run() {
    let checker = Drifting::default().checker().spawn_bfs().join();
    assert_eq!(checker.discovery("at 1"), None);
    let error = message(checker.outcome());
    assert!(error.contains("another state"), "{error}");
}
