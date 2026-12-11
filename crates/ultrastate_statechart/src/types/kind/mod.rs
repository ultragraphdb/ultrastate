// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a row is.

/// What a row is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    /// A state.
    State,
    /// A state's entry action.
    Entry,
    /// A state's exit action.
    Exit,
    /// The machine's initial transition, or a state's.
    Initial,
    /// A state's history, with its default.
    History,
    /// A signal's outcome in a state: a transition, internal or not, or
    /// the event left to the parent.
    Transition,
    /// A choice: a signal, or a guard, whose outcome is the branches
    /// below it.
    Choice,
    /// A branch of a choice with an outcome of its own.
    Branch,
}
