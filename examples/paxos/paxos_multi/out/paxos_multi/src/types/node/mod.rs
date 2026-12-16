// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 3ed534c96b421868c38d4c6a3ec028c44004e178d1ea2fe8cdf666cbba55bab5

//! The type `Node`.

use crate::{narrow, Int, Set, Status, Vote};

/// `Node` (ParliamentLegislator.tla:50).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    /// `me` (ParliamentLegislator.tla:50).
    pub(crate) me: Int,
    /// `outcome` (ParliamentLegislator.tla:52).
    pub(crate) outcome: [Int; 2],
    /// `lastTried` (ParliamentLegislator.tla:52).
    pub(crate) last_tried: Int,
    /// `nextBal` (ParliamentLegislator.tla:53).
    pub(crate) next_bal: Int,
    /// `prevBal` (ParliamentLegislator.tla:53).
    pub(crate) prev_bal: [Int; 2],
    /// `prevDec` (ParliamentLegislator.tla:54).
    pub(crate) prev_dec: [Int; 2],
    /// `status` (ParliamentLegislator.tla:56).
    pub(crate) status: Status,
    /// `senders` (ParliamentLegislator.tla:56).
    pub(crate) senders: Set,
    /// `maxVote` (ParliamentLegislator.tla:57).
    pub(crate) max_vote: [Vote; 2],
    /// `quorum` (ParliamentLegislator.tla:57).
    pub(crate) quorum: Set,
    /// `decree` (ParliamentLegislator.tla:58).
    pub(crate) decree: [Int; 2],
    /// `voters` (ParliamentLegislator.tla:59).
    pub(crate) voters: [Set; 2],
}

impl Node {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    #[expect(clippy::too_many_arguments, reason = "a parameter per field")]
    pub fn try_new(
        me: i32,
        outcome: [Int; 2],
        last_tried: i32,
        next_bal: i32,
        prev_bal: [Int; 2],
        prev_dec: [Int; 2],
        status: Status,
        senders: Set,
        max_vote: [Vote; 2],
        quorum: Set,
        decree: [Int; 2],
        voters: [Set; 2],
    ) -> Option<Self> {
        let valid = (0..=2).contains(&me)
            && outcome
                .iter()
                .all(|&item0| (-1..=1).contains(&i32::from(item0)))
            && (-1..=1).contains(&last_tried)
            && (-1..=1).contains(&next_bal)
            && prev_bal
                .iter()
                .all(|&item0| (-1..=1).contains(&i32::from(item0)))
            && prev_dec
                .iter()
                .all(|&item0| (-1..=1).contains(&i32::from(item0)))
            && (senders & !7) == 0
            && (quorum & !7) == 0
            && decree
                .iter()
                .all(|&item0| (-1..=1).contains(&i32::from(item0)))
            && voters.iter().all(|&item0| (item0 & !7) == 0);
        if !valid {
            return None;
        }
        Some(Self {
            me: narrow(me),
            outcome,
            last_tried: narrow(last_tried),
            next_bal: narrow(next_bal),
            prev_bal,
            prev_dec,
            status,
            senders,
            max_vote,
            quorum,
            decree,
            voters,
        })
    }

    /// `me` (ParliamentLegislator.tla:50).
    #[must_use]
    pub fn me(&self) -> i32 {
        i32::from(self.me)
    }

    /// `outcome` (ParliamentLegislator.tla:52).
    #[must_use]
    pub fn outcome(&self) -> [Int; 2] {
        self.outcome
    }

    /// `lastTried` (ParliamentLegislator.tla:52).
    #[must_use]
    pub fn last_tried(&self) -> i32 {
        i32::from(self.last_tried)
    }

    /// `nextBal` (ParliamentLegislator.tla:53).
    #[must_use]
    pub fn next_bal(&self) -> i32 {
        i32::from(self.next_bal)
    }

    /// `prevBal` (ParliamentLegislator.tla:53).
    #[must_use]
    pub fn prev_bal(&self) -> [Int; 2] {
        self.prev_bal
    }

    /// `prevDec` (ParliamentLegislator.tla:54).
    #[must_use]
    pub fn prev_dec(&self) -> [Int; 2] {
        self.prev_dec
    }

    /// `status` (ParliamentLegislator.tla:56).
    #[must_use]
    pub fn status(&self) -> Status {
        self.status
    }

    /// `senders` (ParliamentLegislator.tla:56).
    #[must_use]
    pub fn senders(&self) -> Set {
        self.senders
    }

    /// `maxVote` (ParliamentLegislator.tla:57).
    #[must_use]
    pub fn max_vote(&self) -> [Vote; 2] {
        self.max_vote
    }

    /// `quorum` (ParliamentLegislator.tla:57).
    #[must_use]
    pub fn quorum(&self) -> Set {
        self.quorum
    }

    /// `decree` (ParliamentLegislator.tla:58).
    #[must_use]
    pub fn decree(&self) -> [Int; 2] {
        self.decree
    }

    /// `voters` (ParliamentLegislator.tla:59).
    #[must_use]
    pub fn voters(&self) -> [Set; 2] {
        self.voters
    }
}
