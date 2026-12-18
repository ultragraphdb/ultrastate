// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The `eventually` properties, checked once the search has ended, on the states it generated.
//!
//! A counterexample to `eventually P` runs from an initial state through states where `P` does
//! not hold and either stops at a terminal state or comes back to a state it passed, and so
//! loops for ever. Checking for both after the search follows stateright's pull requests #88
//! and #89 (<https://github.com/stateright/stateright>); this implementation is UltraState's own.
//!
//! A model that declares fairness is checked by [`fair`](crate::utils::fair) instead.

mod descent;

use crate::utils::fair;
use crate::utils::panic_message::panic_message;
use crate::utils::run::Run;
use crate::utils::watch::Watch;
use crate::{Expectation, Model, SweepError};
use std::hash::Hash;
use std::thread::JoinHandle;

/// Joins `workers`, the threads of the search, and then checks the `eventually` properties of
/// `run`, unless it was aborted.
pub(crate) fn after<M>(run: &Run<M>, workers: Vec<JoinHandle<()>>)
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    for worker in workers {
        if let Err(payload) = worker.join() {
            run.record_error(SweepError::Panicked {
                message: panic_message(payload.as_ref()),
            });
        }
    }
    if run.aborted() {
        return;
    }
    if !run.fairness.is_empty() {
        fair::check(run);
        return;
    }
    let mut watch = Watch::new(run);
    for property in &run.properties {
        if property.expectation() != Expectation::Eventually {
            continue;
        }
        match descent::counterexample(run, property, &mut watch) {
            Ok(Some(path)) => run.record(property, path),
            Ok(None) => {}
            Err(descent::Stopped) => return,
        }
    }
}
