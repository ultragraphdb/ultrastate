// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A property cloned whether or not its model is `Clone`.

use crate::{Model, Property};

impl<M: Model> Clone for Property<M> {
    /// The same name, expectation and condition; a condition is a function pointer.
    fn clone(&self) -> Self {
        Self::new(self.expectation(), self.name(), self.condition())
    }
}
