// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 2ee9151865c13b2f4174b9264026f6e5e10651bf7bfccae9bae6163bcca1f4a9

//! Every value of `EntrySeq1` (RaftServer.tla:51), and α checked over them.

use raft::EntrySeq1;
use ultrastate_tla::Oracle;

use super::combine::sequences;
use crate::AlphaCheck;

/// Checks α over every value of `EntrySeq1`, whose type has 3 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("EntrySeq1", None), 3, &values());
}

/// Every value of `EntrySeq1`: each sequence `try_from_items` builds of at most 2 items, one more
/// than it holds.
pub(super) fn values() -> Vec<EntrySeq1> {
    sequences(super::entry::values(), 2)
        .into_iter()
        .filter_map(EntrySeq1::try_from_items)
        .collect()
}
