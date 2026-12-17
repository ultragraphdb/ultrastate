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
// Content:    sha256 1cef21647e2cdfb4e6f0c32d52d3342558846bce9f5f3df1ed934a5442764465

//! Every value of `TermServerSet` (RaftTransferCluster.tla:29), and α checked over them.

use raft_transfer::TermServerSet;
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
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            elements.push((x0, x1));
        }
    }
    elements.push((-1, 0));
    sets(&elements, TermServerSet::try_from_elements)
}
