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
// Content:    sha256 e201ef9684038987419fff9d14372452bae4ffd7b268f340eae613498b43bdb5

//! The variants of `Event` and their fields.

use crate::{Int, Set, Vote};

/// The variants of `Event` (ParliamentLegislator.tla:76) and their fields, as `Event::case` gives
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventCase {
    /// `tag = "TryNewBallot"`.
    TryNewBallot {
        /// `b` (ParliamentLegislator.tla:72).
        b: Int,
    },
    /// `tag = "Propose"`.
    Propose {
        /// `num` (ParliamentLegislator.tla:73).
        num: Int,
        /// `d` (ParliamentLegislator.tla:73).
        d: Int,
    },
    /// `tag = "Forget"`.
    Forget,
    /// `tag = "NextBallot"`.
    NextBallot {
        /// `to` (ParliamentLegislator.tla:62).
        to: Int,
        /// `b` (ParliamentLegislator.tla:62).
        b: Int,
        /// `n` (ParliamentLegislator.tla:62).
        n: Int,
    },
    /// `tag = "LastVote"`.
    LastVote {
        /// `to` (ParliamentLegislator.tla:63).
        to: Int,
        /// `b` (ParliamentLegislator.tla:63).
        b: Int,
        /// `pst` (ParliamentLegislator.tla:63).
        pst: Int,
        /// `vote` (ParliamentLegislator.tla:64).
        vote: [Vote; 2],
        /// `known` (ParliamentLegislator.tla:64).
        known: [Int; 2],
    },
    /// `tag = "BeginBallot"`.
    BeginBallot {
        /// `to` (ParliamentLegislator.tla:65).
        to: Int,
        /// `b` (ParliamentLegislator.tla:65).
        b: Int,
        /// `q` (ParliamentLegislator.tla:66).
        q: Set,
        /// `num` (ParliamentLegislator.tla:66).
        num: Int,
        /// `d` (ParliamentLegislator.tla:66).
        d: Int,
    },
    /// `tag = "Voted"`.
    Voted {
        /// `to` (ParliamentLegislator.tla:67).
        to: Int,
        /// `b` (ParliamentLegislator.tla:67).
        b: Int,
        /// `num` (ParliamentLegislator.tla:67).
        num: Int,
        /// `pst` (ParliamentLegislator.tla:68).
        pst: Int,
    },
    /// `tag = "Success"`.
    Success {
        /// `to` (ParliamentLegislator.tla:69).
        to: Int,
        /// `num` (ParliamentLegislator.tla:69).
        num: Int,
        /// `d` (ParliamentLegislator.tla:69).
        d: Int,
    },
}
