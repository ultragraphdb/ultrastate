// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 475e41c140268a3cab64aaed7a7ed507b47a031336c92348a02e7c551a5c6a4c

//! Every value of `TermServerServerSet` (RaftTransferCluster.tla:28), and α checked over them.

use raft_transfer::TermServerServerSet;
use ultrastate_tla::Oracle;

use super::combine::sets;
use crate::AlphaCheck;

/// Checks α over every value of `TermServerServerSet`, whose type has 4096 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("TermServerServerSet", None), 4096, &values());
}

/// Every value of `TermServerServerSet`: each set `try_from_elements` builds of a subset of its
/// elements and of a tuple outside them.
pub(super) fn values() -> Vec<TermServerServerSet> {
    let mut elements = Vec::new();
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            for x2 in 0..=1 {
                elements.push((x0, x1, x2));
            }
        }
    }
    elements.push((-1, 0, 0));
    sets(&elements, TermServerServerSet::try_from_elements)
}
