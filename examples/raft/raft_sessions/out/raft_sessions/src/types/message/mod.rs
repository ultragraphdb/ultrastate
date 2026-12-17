// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 4c0e925a948c1f286c98aa59321d694cf00d32e94234f30e37eecf1650dabbb5

//! The type `Message`.

mod message_case;
mod message_debug;
mod message_index;
use crate::{narrow, Int};
pub use message_case::MessageCase;

/// `Message` (RaftSessions.tla:43): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Message(pub(crate) MessageCase);

impl Message {
    /// The variant `Snapshot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn snapshot(to: i32, at_value: i32, last: [Int; 2]) -> Option<Self> {
        let valid = (0..=1).contains(&to)
            && (0..=2).contains(&at_value)
            && last
                .iter()
                .all(|&item0| (0..=1).contains(&i32::from(item0)));
        if !valid {
            return None;
        }
        Some(Self(MessageCase::Snapshot {
            to: narrow(to),
            at: narrow(at_value),
            last,
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> MessageCase {
        self.0
    }
}
