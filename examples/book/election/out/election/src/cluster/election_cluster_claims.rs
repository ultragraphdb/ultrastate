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
// Content:    sha256 672e4936c43cf259de9e030f0c7c19637747d347229a853b821c653d6ecc941b

//! The claims of `ElectionCluster`.

use crate::{at, ElectionCluster, ID};

impl ElectionCluster {
    /// `OneLeader` (ElectionCluster.tla:40).
    #[must_use]
    pub fn one_leader(&self) -> bool {
        ID.iter().copied().all(|p| {
            ID.iter()
                .copied()
                .all(|q| !(at(&self.nodes, p).leader && at(&self.nodes, q).leader) || (p == q))
        })
    }
}
