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
// Content:    sha256 13aca1cb747b605f63f4dcc0d25653d5e1ae9010abaae973d49dd7b4c1c495a7

//! The type `Message`.

mod message_case;
mod message_debug;
mod message_index;
use crate::narrow;
pub use message_case::MessageCase;

/// `Message` (RaftReads.tla:43): a value of one of its variants, built by the checked constructor
/// of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Message(pub(crate) MessageCase);

impl Message {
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
        Some(Self(MessageCase::Check {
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
        Some(Self(MessageCase::Answer {
            to: narrow(to),
            from: narrow(from),
            term: narrow(term),
            read: narrow(read),
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> MessageCase {
        self.0
    }
}
