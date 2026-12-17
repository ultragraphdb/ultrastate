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
// Content:    sha256 cd49e2c01d1df22b473b13b15b13a3a9e4d247131b2c5e914d7d7ae89cbfd29e

//! The variants of `Message` and their fields.

use crate::Int;

/// The variants of `Message` (ElectionNode.tla:30) and their fields, as `Message::case` gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MessageCase {
    /// `tag = "Ask"`.
    Ask {
        /// `to` (ElectionNode.tla:30).
        to: Int,
        /// `from` (ElectionNode.tla:30).
        from: Int,
    },
    /// `tag = "Grant"`.
    Grant {
        /// `to` (ElectionNode.tla:30).
        to: Int,
        /// `from` (ElectionNode.tla:30).
        from: Int,
    },
}
