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
// Content:    sha256 109691f31cca5daf63c45ddb6115a6b53d099f42b4da02b4cdd5217d4d27de7d

//! The claims of `RaftReadsCluster`.

use crate::{at, bit, is_majority, RaftReadsCluster, READ, SERVER, TERM};

impl RaftReadsCluster {
    /// `MajorityWasStillThere` (RaftReadsCluster.tla:65).
    #[must_use]
    pub fn majority_was_still_there(&self) -> bool {
        SERVER.iter().copied().all(|p| {
            TERM.iter().copied().all(|t| {
                READ.iter().copied().all(|n| {
                    !self.answered.contains((p, t, n))
                        || is_majority(
                            SERVER
                                .iter()
                                .copied()
                                .filter(|&q| (q == p) || self.still.contains((p, t, n, q)))
                                .fold(0, |acc, x| acc | bit(x)),
                        )
                })
            })
        })
    }

    /// `EndsWithItsTerm` (RaftReadsCluster.tla:70).
    #[must_use]
    pub fn ends_with_its_term(&self) -> bool {
        SERVER.iter().copied().all(|p| {
            !(i32::from(at(&self.nodes, p).sent) > 0)
                || self.asked.contains((
                    p,
                    i32::from(at(&self.nodes, p).term),
                    i32::from(at(&self.nodes, p).sent),
                ))
        })
    }
}
