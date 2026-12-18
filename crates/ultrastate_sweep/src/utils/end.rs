// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! How the search of a run ended, or that it goes on.

use crate::Bound;

/// The state of a run's search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    /// Threads still visit states.
    Open,
    /// Every state generated was visited.
    Complete,
    /// A bound was reached: the states, the time, or the time during the work after the search.
    Stopped(Bound),
    /// A thread panicked, or the run was dropped before it was joined.
    Aborted,
}

impl End {
    /// The end after a stop at `bound`: a run still open, or complete with work after the
    /// search left, is stopped there; one stopped or aborted before keeps its end.
    pub(crate) fn stopped_at(self, bound: Bound) -> Self {
        match self {
            End::Open | End::Complete => End::Stopped(bound),
            End::Stopped(_) | End::Aborted => self,
        }
    }
}
