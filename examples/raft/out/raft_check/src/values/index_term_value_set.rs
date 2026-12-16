// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:47:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 7a4bc257716eec3bf1da0e03e67465dc31589a402b74ebbb5426e540c65f7740
// Commit:     6eb8b1d88552 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/MCRaftCluster.cfg examples/raft/out
// Content:    sha256 4e02aa6502563e8153e85bc10a7e19296eeb84c0af30c3d2c7237c614a15dda8

//! Every value of `IndexTermValueSet` (RaftCluster.tla:42), and α checked over them.

use raft::IndexTermValueSet;
use ultrastate_tla::Oracle;

use super::combine::sets;
use crate::AlphaCheck;

/// Checks α over every value of `IndexTermValueSet`, whose type has 64 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("IndexTermValueSet", None), 64, &values());
}

/// Every value of `IndexTermValueSet`: each set `try_from_elements` builds of a subset of its
/// elements and of a tuple outside them.
pub(super) fn values() -> Vec<IndexTermValueSet> {
    let mut elements = Vec::new();
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            for x2 in 0..=0 {
                elements.push((x0, x1, x2));
            }
        }
    }
    elements.push((-1, 0, 0));
    sets(&elements, IndexTermValueSet::try_from_elements)
}
