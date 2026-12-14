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
// Content:    sha256 a8da9a4261c6774419245e317cfb98b4a815c85bda861125275d6a3042e38124

//! The type `LocalEvent`.

use crate::{Int, Set};

/// `LocalEvent` (SynodPriest.tla:54).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LocalEvent {
    /// `tag = "TryNewBallot"`.
    TryNewBallot {
        /// `b` (SynodPriest.tla:55).
        b: Int,
    },
    /// `tag = "SendNextBallot"`.
    SendNextBallot {
        /// `to` (SynodPriest.tla:56).
        to: Int,
    },
    /// `tag = "SendBeginBallot"`.
    SendBeginBallot {
        /// `to` (SynodPriest.tla:56).
        to: Int,
    },
    /// `tag = "SendSuccess"`.
    SendSuccess {
        /// `to` (SynodPriest.tla:56).
        to: Int,
    },
    /// `tag = "StartPolling"`.
    StartPolling {
        /// `q` (SynodPriest.tla:57).
        q: Set,
        /// `d` (SynodPriest.tla:57).
        d: Int,
    },
    /// `tag = "SendLastVote"`.
    SendLastVote,
    /// `tag = "SendVoted"`.
    SendVoted,
    /// `tag = "Succeed"`.
    Succeed,
    /// `tag = "Forget"`.
    Forget,
}
