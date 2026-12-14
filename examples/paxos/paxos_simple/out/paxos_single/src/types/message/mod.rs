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
// Content:    sha256 11867b8168af22b999960fda19063565ce8d85d0e651b8ec09aa9c75e85da1ca

//! The type `Message`.

mod message_index;
use crate::Int;

/// `Message` (SynodPriest.tla:46).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Message {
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
