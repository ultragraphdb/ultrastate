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
// Content:    sha256 f757be7f8dcc73c158c3cc2e340191a07c413cc49180c380196e70962c96fcb6

//! The claims of `RaftTransferCluster`.

use crate::{at, RaftTransferCluster, NIL, SERVER};

impl RaftTransferCluster {
    /// `EndsWithItsTerm` (RaftTransferCluster.tla:61).
    #[must_use]
    pub fn ends_with_its_term(&self) -> bool {
        SERVER.iter().copied().all(|p| {
            !(i32::from(at(&self.nodes, p).target) != NIL)
                || (at(&self.nodes, p).leads
                    && self.begun.contains((
                        i32::from(at(&self.nodes, p).term),
                        p,
                        i32::from(at(&self.nodes, p).target),
                    )))
        })
    }

    /// `StandsWhenReady` (RaftTransferCluster.tla:67).
    #[must_use]
    pub fn stands_when_ready(&self) -> bool {
        SERVER.iter().copied().all(|p| {
            !at(&self.nodes, p).stand || self.held.contains((i32::from(at(&self.nodes, p).term), p))
        })
    }
}
