// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A run dropped before it is joined stops.

use crate::{Checker, Model};

impl<M: Model> Drop for Checker<M> {
    fn drop(&mut self) {
        if !self.handles.is_empty() {
            self.shared.broker.abort();
        }
    }
}
