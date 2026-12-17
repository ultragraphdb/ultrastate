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
// Content:    sha256 5ae20505616a2c55880452457cbf4a151ad4100a327913f42b99cf14167037eb

//! The type `LocalEvent`.

mod local_event_case;
mod local_event_debug;
use crate::narrow;
pub use local_event_case::LocalEventCase;

/// `LocalEvent` (RaftReads.tla:46): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalEvent(pub(crate) LocalEventCase);

impl LocalEvent {
    /// The variant `Raft` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn raft(term: i32, ready: i32) -> Option<Self> {
        let valid = (0..=1).contains(&term) && (0..=1).contains(&ready);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::Raft {
            term: narrow(term),
            ready: narrow(ready),
        }))
    }

    /// The variant `Ask`.
    #[must_use]
    pub fn ask() -> Self {
        Self(LocalEventCase::Ask)
    }

    /// The variant `Restart`.
    #[must_use]
    pub fn restart() -> Self {
        Self(LocalEventCase::Restart)
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> LocalEventCase {
        self.0
    }
}
