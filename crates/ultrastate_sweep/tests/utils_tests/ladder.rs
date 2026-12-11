// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A ladder: two states on each rung but the first, each leading to both on
//! the next, so
//! that the frontier of a breadth-first run holds at most two states.

use ultrastate_sweep::{Model, Property};

/// A ladder of `rungs` rungs, `2 × rungs - 1` states.
pub struct Ladder {
    pub rungs: u32,
}

impl Model for Ladder {
    /// The rung, and the side of it.
    type State = (u32, bool);
    /// The side of the next rung.
    type Action = bool;

    fn init_states(&self) -> Vec<Self::State> {
        vec![(0, false)]
    }

    fn actions(&self, _state: &Self::State, actions: &mut Vec<Self::Action>) {
        actions.extend([false, true]);
    }

    fn next_state(&self, state: &Self::State, side: Self::Action) -> Option<Self::State> {
        (state.0 + 1 < self.rungs).then_some((state.0 + 1, side))
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always(
            "on the ladder",
            |model: &Self, state: &(u32, bool)| state.0 < model.rungs,
        )]
    }
}
