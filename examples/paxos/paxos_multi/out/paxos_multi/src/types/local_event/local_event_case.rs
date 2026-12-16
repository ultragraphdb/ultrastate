// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 33fddbba0ecbe35f3e870f75ae400258e5dd3e8375285267676d23ec9a17ba60

//! The variants of `LocalEvent` and their fields.

use crate::Int;

/// The variants of `LocalEvent` (ParliamentLegislator.tla:71) and their fields, as
/// `LocalEvent::case` gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LocalEventCase {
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
}
