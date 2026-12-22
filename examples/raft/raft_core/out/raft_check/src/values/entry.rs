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
// Content:    sha256 0c85298a889f0844d39b3829aab0a3da9daaa4136c7337c0da719372137cbab9

//! Every value of `Entry` (RaftServer.tla:35), and α checked over them.

use raft::Entry;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Entry`, whose TLA+ set has 2 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Entry", Some("Entry")), 2, &values());
}

/// Every value of `Entry`: those `try_new` accepts among the combinations of candidate field
/// values, each field's values with every integer of the model and one beyond either end for an
/// integer and both Booleans for a Boolean.
pub(super) fn values() -> Vec<Entry> {
    let mut all = Vec::new();
    for x0 in -2..=4 {
        for x1 in -2..=4 {
            all.extend(Entry::try_new(x0, x1));
        }
    }
    all
}
