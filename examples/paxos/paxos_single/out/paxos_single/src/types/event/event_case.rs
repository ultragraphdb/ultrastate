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
// Content:    sha256 e0dd78719093087ec2e4c2150fc0c84fd363ebd7bdd31fd25ee684ccffe9b88d

//! The variants of `Event` and their fields.

use crate::{Int, Set};

/// The variants of `Event` (SynodPriest.tla:60) and their fields, as `Event::case` gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventCase {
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
    /// `tag = "NextBallot"`.
    NextBallot {
        /// `to` (SynodPriest.tla:47).
        to: Int,
        /// `b` (SynodPriest.tla:47).
        b: Int,
    },
    /// `tag = "LastVote"`.
    LastVote {
        /// `to` (SynodPriest.tla:48).
        to: Int,
        /// `b` (SynodPriest.tla:48).
        b: Int,
        /// `pst` (SynodPriest.tla:48).
        pst: Int,
        /// `vbal` (SynodPriest.tla:49).
        vbal: Int,
        /// `vdec` (SynodPriest.tla:49).
        vdec: Int,
    },
    /// `tag = "BeginBallot"`.
    BeginBallot {
        /// `to` (SynodPriest.tla:50).
        to: Int,
        /// `b` (SynodPriest.tla:50).
        b: Int,
        /// `d` (SynodPriest.tla:50).
        d: Int,
    },
    /// `tag = "Voted"`.
    Voted {
        /// `to` (SynodPriest.tla:51).
        to: Int,
        /// `b` (SynodPriest.tla:51).
        b: Int,
        /// `pst` (SynodPriest.tla:51).
        pst: Int,
    },
    /// `tag = "Success"`.
    Success {
        /// `to` (SynodPriest.tla:52).
        to: Int,
        /// `d` (SynodPriest.tla:52).
        d: Int,
    },
}
