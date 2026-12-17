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
// Content:    sha256 fa7bc99c298ac012d932b5d353096162d454a77e7dc02f422cdc7c6bdd0b9d38

//! The type `Event`.

mod event_case;
mod event_debug;
mod event_from;
use crate::narrow;
pub use event_case::EventCase;

/// `Event` (RaftReads.tla:47): a value of one of its variants, built by the checked constructor of
/// its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Event(pub(crate) EventCase);

impl Event {
    /// The variant `Raft` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn raft(term: i32, ready: i32) -> Option<Self> {
        let valid = (0..=1).contains(&term) && (0..=1).contains(&ready);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Raft {
            term: narrow(term),
            ready: narrow(ready),
        }))
    }

    /// The variant `Ask`.
    #[must_use]
    pub fn ask() -> Self {
        Self(EventCase::Ask)
    }

    /// The variant `Restart`.
    #[must_use]
    pub fn restart() -> Self {
        Self(EventCase::Restart)
    }

    /// The variant `Check` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn check(to: i32, from: i32, term: i32, read: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=2).contains(&from)
            && (0..=1).contains(&term)
            && (0..=1).contains(&read);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Check {
            to: narrow(to),
            from: narrow(from),
            term: narrow(term),
            read: narrow(read),
        }))
    }

    /// The variant `Answer` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn answer(to: i32, from: i32, term: i32, read: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=2).contains(&from)
            && (0..=1).contains(&term)
            && (0..=1).contains(&read);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Answer {
            to: narrow(to),
            from: narrow(from),
            term: narrow(term),
            read: narrow(read),
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> EventCase {
        self.0
    }
}
