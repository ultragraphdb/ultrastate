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
// Content:    sha256 af3cb7c2add08dab050c8b71331e27211a986a400461261cf89cb0756f48700b

//! The arm of `step` for the event `Answer`.

use crate::{bit, confirm, quiet, Int, Node, NodeOut};

/// From the arm `e.tag = "Answer"` of `Step` (RaftReads.tla:86).
pub(crate) fn step_answer(s: Node, e_from: Int, e_term: Int, e_read: Int) -> NodeOut {
    if (e_term == s.term) && (e_read == s.sent) && (s.done < s.sent) {
        quiet(confirm({
            let mut r = s;
            let old = r.answers;
            r.answers = old | bit(i32::from(e_from));
            r
        }))
    } else {
        quiet(s)
    }
}
