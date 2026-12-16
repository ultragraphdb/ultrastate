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
// Content:    sha256 480d7399f05023b2f53b3a2768eb9965b9a6b291aaca6b602c0a53ea2596fe0d

//! The variants of `LocalEvent` and their fields.

use crate::{Int, Set};

/// The variants of `LocalEvent` (SynodPriest.tla:54) and their fields, as `LocalEvent::case` gives
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LocalEventCase {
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
