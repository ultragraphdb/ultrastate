// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A model small enough to count by hand.

use ultrastate_sweep::{Model, Property};

/// A point on a grid of `(side + 1)²` points, starting at the origin. Each
/// point offers three actions: a step right, a step up, and a wait that
/// leads to no next state. A step off the grid leaves the boundary.
///
/// By hand, for side `n`: `(n + 1)²` states; three events each; a step
/// right from each point but the `n + 1` on the right edge, and a step up
/// from each but the `n + 1` on the top edge, so `2 n (n + 1)` steps; a
/// depth of `2 n`.
pub struct Grid {
    pub side: u8,
}

/// An action on the grid.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Move {
    Right,
    Up,
    Wait,
}

impl Model for Grid {
    type State = (u8, u8);
    type Action = Move;

    fn init_states(&self) -> Vec<Self::State> {
        vec![(0, 0)]
    }

    fn actions(&self, _state: &Self::State, actions: &mut Vec<Self::Action>) {
        actions.extend([Move::Right, Move::Up, Move::Wait]);
    }

    fn next_state(&self, state: &Self::State, action: Self::Action) -> Option<Self::State> {
        let (x, y) = *state;
        match action {
            Move::Right => Some((x + 1, y)),
            Move::Up => Some((x, y + 1)),
            Move::Wait => None,
        }
    }

    fn within_boundary(&self, state: &Self::State) -> bool {
        state.0 <= self.side && state.1 <= self.side
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::sometimes("one step right", |_, s: &(u8, u8)| *s == (1, 0)),
            Property::always("on the grid", |grid: &Grid, s: &(u8, u8)| {
                s.0 <= grid.side && s.1 <= grid.side
            }),
        ]
    }
}
