// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A panic of any payload fails the run, and a visitor that is no visitor
//! does nothing.

use crate::utils_tests::grid::Grid;
use ultrastate_sweep::{CheckerVisitor, Model, NoVisitor, Path, SweepError};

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

#[test]
fn no_visitor_visits_nothing() {
    CheckerVisitor::<Grid>::visit(
        &NoVisitor::default(),
        &Grid { side: 0 },
        Path::new(vec![], (0, 0)),
    );
    assert_eq!(NoVisitor::default(), NoVisitor::default());
}
