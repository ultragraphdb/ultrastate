// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A square grid walked right, up or diagonally: the shortest path to
//! `(x, y)` takes `max(x, y)` steps, and paths of up to `x + y` steps reach
//! it too.

use ultrastate_sweep::{Model, Property};

/// A grid of `side × side` states, from `(0, 0)`.
pub struct DiagonalGrid {
    pub side: u32,
}

/// A step of the walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Move {
    Right,
    Up,
    Diagonal,
}

impl Model for DiagonalGrid {
    type State = (u32, u32);
    type Action = Move;

    fn init_states(&self) -> Vec<Self::State> {
        vec![(0, 0)]
    }

    fn actions(&self, _state: &Self::State, actions: &mut Vec<Self::Action>) {
        actions.extend([Move::Right, Move::Up, Move::Diagonal]);
    }

    fn next_state(&self, &(x, y): &Self::State, step: Self::Action) -> Option<Self::State> {
        let (x, y) = match step {
            Move::Right => (x + 1, y),
            Move::Up => (x, y + 1),
            Move::Diagonal => (x + 1, y + 1),
        };
        (x < self.side && y < self.side).then_some((x, y))
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always(
            "on the grid",
            |model: &Self, state: &(u32, u32)| state.0 < model.side && state.1 < model.side,
        )]
    }
}
