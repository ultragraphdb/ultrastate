// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Two dials, each turned up by one notch at a time.

use ultrastate_sweep::{Model, Property};

/// Two dials of 256 notches, which wrap around. Every one of their 65,536 settings is
/// reachable, and each offers both turns.
pub struct Dials {
    /// The setting the property "at the goal" looks for, if any.
    pub goal: Option<(u8, u8)>,
}

/// Which dial to turn.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Turn {
    Left,
    Right,
}

impl Model for Dials {
    type State = (u8, u8);
    type Action = Turn;

    fn init_states(&self) -> Vec<(u8, u8)> {
        vec![(0, 0)]
    }

    fn actions(&self, _: &(u8, u8), actions: &mut Vec<Turn>) {
        actions.extend([Turn::Left, Turn::Right]);
    }

    fn next_state(&self, &(left, right): &(u8, u8), turn: Turn) -> Option<(u8, u8)> {
        Some(match turn {
            Turn::Left => (left.wrapping_add(1), right),
            Turn::Right => (left, right.wrapping_add(1)),
        })
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::sometimes(
            "at the goal",
            |dials: &Dials, setting| dials.goal == Some(*setting),
        )]
    }
}
