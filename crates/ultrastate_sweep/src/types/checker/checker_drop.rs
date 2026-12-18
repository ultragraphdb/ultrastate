// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A run dropped before it is joined stops.

use crate::{Checker, Model};

impl<M: Model> Drop for Checker<M> {
    /// Aborts the search of a run whose threads were not joined, so that they end.
    fn drop(&mut self) {
        if !self.threads.is_empty() {
            self.run.pool.abort();
        }
    }
}
