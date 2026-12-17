// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 081ef7e039ae903070f0d246f3600139a68a1cd58cca590a15dd1e92ab254ae6

//! Every value of `EntrySeq2` (RaftServer.tla:39), and α checked over them.

use raft::EntrySeq2;
use ultrastate_tla::Oracle;

use super::combine::sequences;
use crate::AlphaCheck;

/// Checks α over every value of `EntrySeq2`, whose type has 7 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("EntrySeq2", None), 7, &values());
}

/// Every value of `EntrySeq2`: each sequence `try_from_items` builds of at most 3 items, one more
/// than it holds.
pub(super) fn values() -> Vec<EntrySeq2> {
    sequences(super::entry::values(), 3)
        .into_iter()
        .filter_map(EntrySeq2::try_from_items)
        .collect()
}
