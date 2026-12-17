// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 db9a3fabc1de187399e02badb6fe8909b6b591d670fbedab6d12277a94436e8d

//! The arm of `step` for the event `Crash`.

use crate::{narrow, quiet, Node, NodeOut};

/// From the arm `e.tag = "Crash"` of `Step` (ElectionNode.tla:57).
pub(crate) fn step_crash(s: Node) -> NodeOut {
    quiet({
        let mut r = s;
        let old = i32::from(r.vote);
        r.vote = narrow(old);
        r.backers = 0;
        r.leader = false;
        r
    })
}
