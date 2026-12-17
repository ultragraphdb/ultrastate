// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Where a piece of the exploration begins.

use crate::utils_tests::Disk;
use synod_node::SynodProgram;

/// A machine of which nothing matters but this. Every piece of the exploration begins at one and ends
/// at others.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Root {
    pub at: At,
    /// Whether a call to the system may still fail.
    pub may_fail: bool,
}

/// What the disk surely holds, and what the program does: nothing, or it waits.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum At {
    /// Switched off, and the program has not reported its record as made.
    Unmade(Disk),
    /// Switched off, the record made.
    Off(Disk),
    /// The program waits for an event.
    Resting(SynodProgram, Disk),
}

impl Root {
    /// An empty disk, and nothing done yet.
    pub fn new_machine(may_fail: bool) -> Self {
        Self {
            at: At::Unmade(Disk::default()),
            may_fail,
        }
    }

    /// Whether the program waits for an event.
    pub const fn is_resting(&self) -> bool {
        matches!(self.at, At::Resting(..))
    }

    pub const fn disk(&self) -> &Disk {
        match &self.at {
            At::Unmade(disk) | At::Off(disk) | At::Resting(_, disk) => disk,
        }
    }
}
