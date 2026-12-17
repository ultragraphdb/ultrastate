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
// Content:    sha256 bc335ac5515e9ff4f7b603951ef796bc0b3051defeed7b1a6ce8258de2532ce6

//! The type `Event`.

mod event_case;
mod event_debug;
mod event_from;
use crate::{narrow, Int};
pub use event_case::EventCase;

/// `Event` (RaftSessions.tla:49): a value of one of its variants, built by the checked constructor
/// of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Event(pub(crate) EventCase);

impl Event {
    /// The variant `Apply` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn apply(client: i32, serial: i32) -> Option<Self> {
        let valid = (0..=1).contains(&client) && serial == 1;
        if !valid {
            return None;
        }
        Some(Self(EventCase::Apply {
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
        Some(Self(EventCase::Ship { to: narrow(to) }))
    }

    /// The variant `Restart`.
    #[must_use]
    pub fn restart() -> Self {
        Self(EventCase::Restart)
    }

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
        Some(Self(EventCase::Snapshot {
            to: narrow(to),
            at: narrow(at_value),
            last,
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> EventCase {
        self.0
    }
}
