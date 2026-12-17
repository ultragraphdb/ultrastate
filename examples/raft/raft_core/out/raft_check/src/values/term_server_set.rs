// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 67b1459967c436374df57ed69c9d6aca6d4ef09fe12ed9b1c3fc363c6444fc96

//! Every value of `TermServerSet` (RaftCluster.tla:67), and α checked over them.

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
