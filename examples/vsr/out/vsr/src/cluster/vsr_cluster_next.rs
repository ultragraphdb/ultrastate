// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 9b4dda0c457bd992918952e1ae675f60aae34fb02b46d84e54b109237cacd65a

//! The step of `VsrCluster`.

use crate::{at, at_mut, newly_committed_commitment_seq1, step, Action, VsrCluster};

impl VsrCluster {
    /// `Take(i, e)` (VsrCluster.tla:44) for `action`, one of `self.actions()`: the next state, or
    /// `None` where the step changes no node and sends no message `net` lacks.
    #[must_use]
    pub fn next(&self, action: Action) -> Option<Self> {
        let (i, e) = (action.node(), action.event());
        let r = step(at(&self.nodes, i), e);
        if r.node == at(&self.nodes, i) && r.out.iter().all(|m| self.net.contains(m)) {
            return None;
        }
        let committed = self
            .committed
            .concat(newly_committed_commitment_seq1(r.node, self.committed));
        let mut nodes = self.nodes;
        if let Some(slot) = at_mut(&mut nodes, i) {
            *slot = r.node;
        }
        let mut net = self.net;
        for m in r.out.iter() {
            net = net.with(m);
        }
        Some(Self {
            nodes,
            net,
            committed,
        })
    }
}
