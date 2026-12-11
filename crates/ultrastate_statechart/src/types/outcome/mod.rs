// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a transition, a choice or a branch leads to.

/// What a transition, a choice or a branch leads to.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Outcome {
    /// Nothing: the row is a state, an entry or an exit.
    None,
    /// A target state.
    Target,
    /// A target state, entered through its history.
    History,
    /// No state changes: an internal transition.
    Internal,
    /// The event is left to the parent.
    Pass,
    /// The branches below.
    Choice,
}
