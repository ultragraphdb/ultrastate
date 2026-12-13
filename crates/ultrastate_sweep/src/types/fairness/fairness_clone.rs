// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A fairness class cloned without requiring the model to be `Clone`.

use crate::{Fairness, Model};

impl<M: Model> Clone for Fairness<M> {
    fn clone(&self) -> Self {
        Fairness::new(self.strength(), self.name(), self.index(), self.class())
    }
}
