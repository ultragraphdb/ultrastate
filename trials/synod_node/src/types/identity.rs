// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `Identity`.

use paxos_single::PRIEST;

/// Which node of which group.
///
/// The number of the group changes whenever a new group takes the place of an old one, so that
/// nothing sent or stored by the old one counts for the new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Identity {
    group: u64,
    me: i32,
}

impl Identity {
    /// Node `me` of group `group`; `None` if the specification has no such node.
    #[must_use]
    pub fn new(group: u64, me: i32) -> Option<Self> {
        PRIEST.contains(&me).then_some(Self { group, me })
    }

    /// The number of the group.
    #[must_use]
    pub const fn group(&self) -> u64 {
        self.group
    }

    /// The node's number in the group.
    #[must_use]
    pub const fn me(&self) -> i32 {
        self.me
    }
}
