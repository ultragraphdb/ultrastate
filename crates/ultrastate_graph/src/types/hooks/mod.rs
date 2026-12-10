// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a machine does at its states.

/// What a machine does at its states, by their number.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Hooks<En, Ex, Be, Ma> {
    /// A state is entered: its entry action.
    pub(crate) enter: En,
    /// A state is exited: its exit action.
    pub(crate) exit: Ex,
    /// A state's initial transition is taken, or the machine's own for
    /// [`NO_STATE`]: its action.
    pub(crate) begin: Be,
    /// A row was taken.
    pub(crate) mark: Ma,
}

impl<En, Ex, Be, Ma> Hooks<En, Ex, Be, Ma> {
    /// What a machine does when a state is entered, when one is exited,
    /// when an initial transition is taken, and when a row is.
    pub const fn new(enter: En, exit: Ex, begin: Be, mark: Ma) -> Self {
        Self {
            enter,
            exit,
            begin,
            mark,
        }
    }
}
