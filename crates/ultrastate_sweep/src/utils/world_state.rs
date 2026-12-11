// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its replayed
// `State`), Apache-2.0.

//! The state a list of answers leads to, replayed on a fresh world.

use crate::utils::broke::Broke;
use crate::utils::world_fns::state_key;
use crate::{Decision, Seen};

/// Where a run stands after a list of answers: the digest of its last
/// quiet point, the answers given since, the decision asked next, what was
/// seen since the last answer, the steps taken and the answers used; and
/// whether a step panicked, or the run differed from the list.
#[derive(Clone, Debug)]
pub(crate) struct WorldState {
    pub(crate) quiet: u128,
    pub(crate) since: Vec<u16>,
    pub(crate) next: Option<Decision>,
    pub(crate) seen: Seen,
    pub(crate) steps: u32,
    pub(crate) used: usize,
    pub(crate) panic: Option<String>,
    pub(crate) mismatch: Option<String>,
}

impl WorldState {
    /// The state's key, as the walk keys it.
    pub(crate) fn key(&self) -> u128 {
        state_key(self.quiet, &self.since, self.next, self.seen)
    }

    /// What breaks here; nothing for a run that differs from its list.
    pub(crate) fn broke(&self) -> Option<Broke> {
        if self.mismatch.is_some() {
            return None;
        }
        if self.panic.is_some() {
            return Some(Broke::Panicked);
        }
        Broke::of(self.seen, self.next.is_some())
    }
}
