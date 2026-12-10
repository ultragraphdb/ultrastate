// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A transition from the state that handles an event to its target.

/// A transition: from the state that handles the event to its target,
/// through the target's history or not.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub struct Step {
    /// The state that handles the event.
    pub(crate) source: u8,
    /// The target.
    pub(crate) target: u8,
    /// Whether the target is entered through its history.
    pub(crate) history: bool,
}

impl Step {
    /// From `source`, the state that handles the event, to `target`,
    /// through its history or not.
    #[must_use]
    pub const fn new(source: u8, target: u8, history: bool) -> Self {
        Self {
            source,
            target,
            history,
        }
    }
}
