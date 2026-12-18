// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A model that panics while it is checked.

use ultrastate_sweep::{Model, Property};

/// A count that steps by one and panics when asked to step on from `at`.
pub struct Fuse {
    pub at: u32,
}

impl Model for Fuse {
    type State = u32;
    type Action = ();

    fn init_states(&self) -> Vec<u32> {
        vec![0]
    }

    fn actions(&self, _: &u32, actions: &mut Vec<()>) {
        actions.push(());
    }

    fn next_state(&self, count: &u32, (): ()) -> Option<u32> {
        assert!(*count != self.at, "the fuse blew at {count}");
        Some(count + 1)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always("burns", |_, _| true)]
    }
}
