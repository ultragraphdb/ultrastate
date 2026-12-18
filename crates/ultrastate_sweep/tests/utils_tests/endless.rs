// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A model whose frontier never empties.

use ultrastate_sweep::{Model, Property};

/// Two counters, either of which a step raises by one; no run of it ends but at a bound.
#[derive(Clone)]
pub struct Endless;

impl Model for Endless {
    type State = (u64, u64);
    /// Whether the second counter is raised.
    type Action = bool;

    fn init_states(&self) -> Vec<(u64, u64)> {
        vec![(0, 0)]
    }

    fn actions(&self, _: &(u64, u64), actions: &mut Vec<bool>) {
        actions.extend([false, true]);
    }

    fn next_state(&self, &(first, second): &(u64, u64), second_up: bool) -> Option<(u64, u64)> {
        Some(if second_up {
            (first, second + 1)
        } else {
            (first + 1, second)
        })
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("counts up", |_, _| true),
            Property::sometimes("two steps out", |_, &(first, second)| first + second == 2),
        ]
    }
}
