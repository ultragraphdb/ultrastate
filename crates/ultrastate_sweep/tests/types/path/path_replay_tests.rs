// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Paths replayed from action indices and actions, and written as indices.

use crate::utils_tests::fn_model::FnModel;
use crate::utils_tests::grid::{Grid, Move};
use crate::utils_tests::linear_equation::{Guess, LinearEquation};
use std::sync::atomic::{AtomicU8, Ordering};
use ultrastate_sweep::{Model, Path, PathRecorder, Property, SweepError};

#[test]
fn can_build_path_from_action_indices() {
    let model = LinearEquation { a: 2, b: 10, c: 14 };
    // The initial state (0, 0), then IncreaseX, IncreaseX, IncreaseY.
    let path = Path::from_action_indices(&model, &[0, 0, 0, 1]).unwrap();
    assert_eq!(path.last_state(), &(2, 1));
    assert_eq!(path.encode(&model).unwrap(), "0/0/0/1");
    assert_eq!(
        path.into_actions(),
        vec![Guess::IncreaseX, Guess::IncreaseX, Guess::IncreaseY]
    );
}

#[test]
fn an_action_without_next_state_keeps_the_state() {
    let model = Grid { side: 1 };
    let path = Path::from_action_indices(&model, &[0, 2, 0]).unwrap();
    assert_eq!(path.clone().into_states(), vec![(0, 0), (0, 0), (1, 0)]);
    assert_eq!(path.into_actions(), vec![Move::Wait, Move::Right]);
}

#[test]
fn fails_without_an_initial_state_of_the_index() {
    let model = FnModel::<&str>(|prev, next| {
        if prev.is_none() {
            next.push("UNEXPECTED");
        }
    });
    let error = Path::from_action_indices(&model, &[999]).unwrap_err();
    assert!(matches!(error, SweepError::Replay { message } if message.contains("index 999")));
    assert!(matches!(
        Path::from_action_indices(&model, &[]),
        Err(SweepError::Replay { .. })
    ));
}

#[test]
fn fails_without_an_action_of_the_index() {
    let model = FnModel::<&str>(|prev, next| match prev {
        None => next.push("expected"),
        Some(_) => next.push("UNEXPECTED"),
    });
    let error = Path::from_action_indices(&model, &[0, 999]).unwrap_err();
    assert!(matches!(error, SweepError::Replay { message } if message.contains("index 999")));
}

#[test]
fn from_actions_follows_offered_actions_only() {
    let model = Grid { side: 1 };
    let path = Path::from_actions(&model, (0, 0), &[Move::Right, Move::Up]).unwrap();
    assert_eq!(path.last_state(), &(1, 1));
    assert_eq!(Path::from_actions(&model, (1, 1), &[]), None, "not initial");
    assert_eq!(
        Path::from_actions(&model, (0, 0), &[Move::Wait]),
        None,
        "no next state"
    );
}

#[test]
fn encode_fails_for_a_path_the_model_does_not_take() {
    let model = FnModel::<u8>(|prev, next| match prev {
        None => next.push(0),
        Some(_) => next.push(1),
    });
    assert_eq!(Path::new(vec![(0, 1)], 1).encode(&model).unwrap(), "0/0");
    assert!(
        matches!(
            Path::new(vec![], 1).encode(&model),
            Err(SweepError::Replay { .. })
        ),
        "the first state is no initial state"
    );
    assert!(
        matches!(
            Path::new(vec![(0, 2)], 2).encode(&model),
            Err(SweepError::Replay { .. })
        ),
        "action 2 is not offered"
    );
}

/// A model whose one action from 0 leads to a later state each time it is
/// taken: every state offers the same actions, so only the state a path
/// reaches tells a replay from the run.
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
        vec![Property::sometimes("is 1", |_, s| *s == 1)]
    }
}

#[test]
pub fn a_discovery_that_replays_to_another_state_fails_the_run() {
    let checker = Drifting::default().checker().spawn_bfs().join();
    assert!(checker.discovery("is 1").is_none());
    match checker.outcome() {
        Err(SweepError::Replay { message }) => {
            assert!(message.contains("another state"), "{message}");
        }
        other => panic!("expected a replay error, got {other:?}"),
    }
}

#[test]
fn a_visit_that_replays_to_another_state_fails_the_run() {
    let checker = Drifting::default()
        .checker()
        .visitor(PathRecorder::new_with_accessor().0)
        .spawn_bfs()
        .join();
    assert!(matches!(checker.outcome(), Err(SweepError::Replay { .. })));
}
