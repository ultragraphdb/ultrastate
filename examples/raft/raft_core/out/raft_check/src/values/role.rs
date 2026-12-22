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
// Content:    sha256 9a202f858b5c71e08f6eb25f32de4bdf32d05906308c161adbcd8d4dbe94004a

//! Every value of `Role` (RaftServer.tla:32), and α checked over them.

use raft::Role;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Role`, whose TLA+ set has 3 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Role", Some("Role")), 3, &values());
}

/// Every value of `Role`, in declaration order.
pub(super) fn values() -> Vec<Role> {
    vec![Role::Follower, Role::Candidate, Role::Leader]
}
