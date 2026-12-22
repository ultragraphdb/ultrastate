// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A walk along a line with one property and settings to be refused.

use ultrastate_sweep::{Covering, Expectation, Fairness, Model, Property};

/// The states 0, 1, … up to `end`, each covering only itself.
pub struct Line {
    pub end: u32,
    /// States above this lie outside the boundary.
    pub boundary: u32,
    pub expectation: Expectation,
    pub fair: bool,
    pub preserved: Vec<&'static str>,
}

impl Line {
    /// A line to `end` without a boundary, whose property "below 3" is preserved.
    pub fn to(end: u32) -> Self {
        Self {
            end,
            boundary: u32::MAX,
            expectation: Expectation::Always,
            fair: false,
            preserved: vec!["below 3"],
        }
    }
}

impl Model for Line {
    type State = u32;
    type Action = u32;

    /// Two initial states; the second lies outside every boundary but the default.
    fn init_states(&self) -> Vec<u32> {
        vec![0, 1_000]
    }

    fn actions(&self, _state: &u32, actions: &mut Vec<u32>) {
        actions.extend([0, 1]);
    }

    /// Action 0 leads nowhere, action 1 one further.
    fn next_state(&self, last_state: &u32, action: u32) -> Option<u32> {
        (action == 1 && *last_state < self.end).then_some(last_state + 1)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::new(self.expectation, "below 3", |_, s: &u32| {
            *s < 3 || *s >= 1_000
        })]
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        let class = Fairness::weak("a step", 0, |_, _, action| *action == 1);
        self.fair.then_some(class).into_iter().collect()
    }

    fn within_boundary(&self, state: &u32) -> bool {
        *state <= self.boundary
    }
}

impl Covering for Line {
    type Control = u32;

    fn control(&self, state: &u32) -> u32 {
        *state
    }

    fn covers(&self, covering: &u32, covered: &u32) -> bool {
        covering == covered
    }

    fn preserved(&self) -> Vec<&'static str> {
        self.preserved.clone()
    }
}
