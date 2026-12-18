// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the checker looks for.

/// The rules of `docs/PROOF_TRANSFER.md`, "What the calling program must do", but the sixth, and three
/// requirements of the check itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rule {
    FirstStored,
    OnlyStep,
    OnlyOurMessages,
    StoredFirst,
    FromLastStored,
    /// What may arrive was counted in the cluster only: outside it, the check is blind.
    InCluster,
    /// A program that never starts, sends or tells keeps all rules.
    Works,
    /// A change made durable for want of room can no longer be lost: the runs that lose it are missing.
    Room,
}

impl Rule {
    /// Every rule's text, in order.
    pub const TEXTS: &'static [&'static str] = &[
        "rule 1: the first node is stored before the first step",
        "rule 2: the state changes only through step",
        "rule 3: only whole messages of this group, for this node",
        "rule 4: stored first, and whole",
        "rule 5: started from the last node stored",
        "the node is one of the cluster's",
        "the program starts, sends and tells",
        "the disk kept every unsynced change: none was made durable for want of room",
    ];

    pub const fn index(self) -> usize {
        self as usize
    }
}
