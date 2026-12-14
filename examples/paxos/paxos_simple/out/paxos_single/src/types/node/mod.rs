// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 7b0a32cce6afc80e4a7e8bb9099aebc3d8c0b7db982575d44e356f12d0d7d475

//! The type `Node`.

use crate::{Int, Set, Status, VoteSlot};

/// `Node` (SynodPriest.tla:38).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    /// `me` (SynodPriest.tla:38).
    pub(crate) me: Int,
    /// `outcome` (SynodPriest.tla:40).
    pub(crate) outcome: Int,
    /// `lastTried` (SynodPriest.tla:40).
    pub(crate) last_tried: Int,
    /// `prevBal` (SynodPriest.tla:40).
    pub(crate) prev_bal: Int,
    /// `prevDec` (SynodPriest.tla:41).
    pub(crate) prev_dec: Int,
    /// `nextBal` (SynodPriest.tla:41).
    pub(crate) next_bal: Int,
    /// `status` (SynodPriest.tla:43).
    pub(crate) status: Status,
    /// `prevVotes` (SynodPriest.tla:43).
    pub(crate) prev_votes: [VoteSlot; 3],
    /// `quorum` (SynodPriest.tla:44).
    pub(crate) quorum: Set,
    /// `voters` (SynodPriest.tla:44).
    pub(crate) voters: Set,
    /// `decree` (SynodPriest.tla:44).
    pub(crate) decree: Int,
}

impl Node {
    /// `me` (SynodPriest.tla:38).
    #[must_use]
    pub fn me(&self) -> i32 {
        i32::from(self.me)
    }

    /// `outcome` (SynodPriest.tla:40).
    #[must_use]
    pub fn outcome(&self) -> i32 {
        i32::from(self.outcome)
    }

    /// `lastTried` (SynodPriest.tla:40).
    #[must_use]
    pub fn last_tried(&self) -> i32 {
        i32::from(self.last_tried)
    }

    /// `prevBal` (SynodPriest.tla:40).
    #[must_use]
    pub fn prev_bal(&self) -> i32 {
        i32::from(self.prev_bal)
    }

    /// `prevDec` (SynodPriest.tla:41).
    #[must_use]
    pub fn prev_dec(&self) -> i32 {
        i32::from(self.prev_dec)
    }

    /// `nextBal` (SynodPriest.tla:41).
    #[must_use]
    pub fn next_bal(&self) -> i32 {
        i32::from(self.next_bal)
    }

    /// `status` (SynodPriest.tla:43).
    #[must_use]
    pub fn status(&self) -> Status {
        self.status
    }

    /// `prevVotes` (SynodPriest.tla:43).
    #[must_use]
    pub fn prev_votes(&self) -> [VoteSlot; 3] {
        self.prev_votes
    }

    /// `quorum` (SynodPriest.tla:44).
    #[must_use]
    pub fn quorum(&self) -> Set {
        self.quorum
    }

    /// `voters` (SynodPriest.tla:44).
    #[must_use]
    pub fn voters(&self) -> Set {
        self.voters
    }

    /// `decree` (SynodPriest.tla:44).
    #[must_use]
    pub fn decree(&self) -> i32 {
        i32::from(self.decree)
    }
}
