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
// Content:    sha256 4e86a38cac27ab0c062800115d77622d134670926064a2d95e5c0d4bcbd71208

//! The arm of `step` for the event `Raft`.

use crate::{narrow, quiet, Int, Node, NodeOut};

/// From the arm `e.tag = "Raft"` of `Step` (RaftReads.tla:65).
pub(crate) fn step_raft(s: Node, e_term: Int, e_ready: Int) -> NodeOut {
    if (e_term == s.term) && (i32::from(e_ready) > 0) {
        quiet({
            let mut r = s;
            r.ready = e_ready;
            r
        })
    } else {
        quiet({
            let mut r = s;
            r.term = e_term;
            r.ready = e_ready;
            r.sent = narrow(0);
            r.done = narrow(0);
            r.index = narrow(0);
            r.answers = 0;
            r
        })
    }
}
