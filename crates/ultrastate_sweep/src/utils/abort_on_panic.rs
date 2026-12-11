// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A guard that closes the frontier's market when its thread unwinds.

use crate::utils::job_broker::JobBroker;

/// Closes the market when the thread holding it unwinds from a panic, so
/// that the other threads stop.
pub(crate) struct AbortOnPanic<'a, J>(pub(crate) &'a JobBroker<J>);

impl<J> Drop for AbortOnPanic<'_, J> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.abort();
        }
    }
}
