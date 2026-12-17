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
// Content:    sha256 7d74fa846ddcc4ae8ab02c30a3ab85deffc46e6b6b3c8c9ff77005ee663fd5b1

//! The type `LocalEvent`.

mod local_event_case;
mod local_event_debug;
use crate::narrow;
pub use local_event_case::LocalEventCase;

/// `LocalEvent` (RaftSessions.tla:46): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalEvent(pub(crate) LocalEventCase);

impl LocalEvent {
    /// The variant `Apply` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn apply(client: i32, serial: i32) -> Option<Self> {
        let valid = (0..=1).contains(&client) && serial == 1;
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::Apply {
            client: narrow(client),
            serial: narrow(serial),
        }))
    }

    /// The variant `Ship` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn ship(to: i32) -> Option<Self> {
        let valid = (0..=1).contains(&to);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::Ship { to: narrow(to) }))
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
