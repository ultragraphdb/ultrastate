// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A property cloned without requiring the model to be `Clone`.

use crate::{Model, Property};

impl<M: Model> Clone for Property<M> {
    fn clone(&self) -> Self {
        Property::new(self.expectation(), self.name(), self.condition())
    }
}
