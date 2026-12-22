// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 4ef4de23b96a31f7d0060f22b8cef9f25ba2b4130bc741035bc17016dec4d8fc

//! The type `LocalEvent`.

mod local_event_case;
mod local_event_debug;
use crate::narrow;
pub use local_event_case::LocalEventCase;

/// `LocalEvent` (RaftServer.tla:56): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalEvent(pub(crate) LocalEventCase);

impl LocalEvent {
    /// The variant `Timeout`.
    #[must_use]
    pub fn timeout() -> Self {
        Self(LocalEventCase::Timeout)
    }

    /// The variant `Restart`.
    #[must_use]
    pub fn restart() -> Self {
        Self(LocalEventCase::Restart)
    }

    /// The variant `ClientRequest` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn client_request(v: i32) -> Option<Self> {
        let valid = v == 0;
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::ClientRequest { v: narrow(v) }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> LocalEventCase {
        self.0
    }
}
