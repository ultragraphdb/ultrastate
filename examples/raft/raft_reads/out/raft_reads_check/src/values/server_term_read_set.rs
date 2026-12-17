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
// Content:    sha256 29355a87a169c6b91ae118cc297bafb12de5864c9428a72a4c76cb3848a45553

//! Every value of `ServerTermReadSet` (RaftReadsCluster.tla:29), and α checked over them.

use raft_reads::ServerTermReadSet;
use ultrastate_tla::Oracle;

use super::combine::sets;
use crate::AlphaCheck;

/// Checks α over every value of `ServerTermReadSet`, whose type has 4096 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("ServerTermReadSet", None), 4096, &values());
}

/// Every value of `ServerTermReadSet`: each set `try_from_elements` builds of a subset of its
/// elements and of a tuple outside them.
pub(super) fn values() -> Vec<ServerTermReadSet> {
    let mut elements = Vec::new();
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            for x2 in 0..=1 {
                elements.push((x0, x1, x2));
            }
        }
    }
    elements.push((-1, 0, 0));
    sets(&elements, ServerTermReadSet::try_from_elements)
}
