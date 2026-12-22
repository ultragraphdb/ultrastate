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
// Content:    sha256 a6cc71e66a76af9d1e6b1a41e5a08fd890e6c12885d3d204b5ea8123053dd4df

//! Every value of `TermServerSet` (RaftCluster.tla:65), and α checked over them.

use raft::TermServerSet;
use ultrastate_tla::Oracle;

use super::combine::sets;
use crate::AlphaCheck;

/// Checks α over every value of `TermServerSet`, whose type has 64 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("TermServerSet", None), 64, &values());
}

/// Every value of `TermServerSet`: each set `try_from_elements` builds of a subset of its elements
/// and of a tuple outside them.
pub(super) fn values() -> Vec<TermServerSet> {
    let mut elements = Vec::new();
    for x0 in 0..=1 {
        for x1 in 0..=2 {
            elements.push((x0, x1));
        }
    }
    elements.push((-1, 0));
    sets(&elements, TermServerSet::try_from_elements)
}
