// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 dc52ffc611dcb9dfd6a4b749d4002ddbd40423f15de0c1307465d4ee483d6154

//! Every value of `MessageSeq2` (RaftReads.tla:48), and α checked over them.

use raft_reads::MessageSeq2;
use ultrastate_tla::Oracle;

use super::combine::sequences;
use crate::AlphaCheck;

/// Checks α over every value of `MessageSeq2`, whose type has 5257 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("MessageSeq2", None), 5257, &values());
}

/// Every value of `MessageSeq2`: each sequence `try_from_items` builds of at most 3 items, one more
/// than it holds.
pub(super) fn values() -> Vec<MessageSeq2> {
    sequences(super::message::values(), 3)
        .into_iter()
        .filter_map(MessageSeq2::try_from_items)
        .collect()
}
