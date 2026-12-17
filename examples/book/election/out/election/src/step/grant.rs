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
// Content:    sha256 009c62990da935979ad7130acbd50e2f755ec1215dd9edf0730e901a55787296

//! The arm of `step` for the event `Grant`.

use crate::{bit, quiet, Int, Node, NodeOut};

/// From the arm `e.tag = "Grant"` of `Step` (ElectionNode.tla:52).
pub(crate) fn step_grant(s: Node, e_from: Int) -> NodeOut {
    quiet({
        let mut r = s;
        let old = r.backers;
        r.backers = old | bit(i32::from(e_from));
        r
    })
}
