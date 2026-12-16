// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 4ffe04c49d5af04e514b40f0e708ab3a8bb982b95f2412a0432196dcd1d0cd3d

//! The type `Node`.

use crate::{narrow, Int, Set, Status, VoteSlot};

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
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    #[expect(clippy::too_many_arguments, reason = "a parameter per field")]
    pub fn try_new(
        me: i32,
        outcome: i32,
        last_tried: i32,
        prev_bal: i32,
        prev_dec: i32,
        next_bal: i32,
        status: Status,
        prev_votes: [VoteSlot; 3],
        quorum: Set,
        voters: Set,
        decree: i32,
    ) -> Option<Self> {
        let valid = (0..=2).contains(&me)
            && (-1..=1).contains(&outcome)
            && (-1..=1).contains(&last_tried)
            && (-1..=1).contains(&prev_bal)
            && (-1..=1).contains(&prev_dec)
            && (-1..=1).contains(&next_bal)
            && (quorum & !7) == 0
            && (voters & !7) == 0
            && (-1..=1).contains(&decree);
        if !valid {
            return None;
        }
        Some(Self {
            me: narrow(me),
            outcome: narrow(outcome),
            last_tried: narrow(last_tried),
            prev_bal: narrow(prev_bal),
            prev_dec: narrow(prev_dec),
            next_bal: narrow(next_bal),
            status,
            prev_votes,
            quorum,
            voters,
            decree: narrow(decree),
        })
    }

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
