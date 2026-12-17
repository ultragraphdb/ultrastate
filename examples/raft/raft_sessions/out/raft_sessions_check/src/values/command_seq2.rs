// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 dcf0de9a0908eed5042d7febc50e1474fbfe9acb854c08e074d4d0b034dbf787

//! Every value of `CommandSeq2` (RaftSessionsCluster.tla:31), and α checked over them.

use raft_sessions::CommandSeq2;
use ultrastate_tla::Oracle;

use super::combine::sequences;
use crate::AlphaCheck;

/// Checks α over every value of `CommandSeq2`, whose type has 7 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("CommandSeq2", None), 7, &values());
}

/// Every value of `CommandSeq2`: each sequence `try_from_items` builds of at most 3 items, one more
/// than it holds.
pub(super) fn values() -> Vec<CommandSeq2> {
    sequences(super::command::values(), 3)
        .into_iter()
        .filter_map(CommandSeq2::try_from_items)
        .collect()
}
