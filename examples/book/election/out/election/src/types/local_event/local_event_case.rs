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
// Content:    sha256 b96eb83bb83b9315d92975ea9c3b5fad18e28797db409ae01a5b8da382677da6

//! The variants of `LocalEvent` and their fields.

use crate::Int;

/// The variants of `LocalEvent` (ElectionNode.tla:31) and their fields, as `LocalEvent::case` gives
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LocalEventCase {
    /// `tag = "Campaign"`.
    Campaign {
        /// `to` (ElectionNode.tla:31).
        to: Int,
    },
    /// `tag = "Win"`.
    Win,
    /// `tag = "Crash"`.
    Crash,
}
