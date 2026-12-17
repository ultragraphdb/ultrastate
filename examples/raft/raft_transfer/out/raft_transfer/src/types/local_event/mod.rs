// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 197ecc0ee2819949cfce3367516d2adfc4392045b776686fb48d3e83be2bcce8

//! The type `LocalEvent`.

mod local_event_case;
mod local_event_debug;
use crate::narrow;
pub use local_event_case::LocalEventCase;

/// `LocalEvent` (RaftTransfer.tla:45): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalEvent(pub(crate) LocalEventCase);

impl LocalEvent {
    /// The variant `Raft` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn raft(term: i32, leads: bool) -> Option<Self> {
        let valid = (0..=2).contains(&term);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::Raft {
            term: narrow(term),
            leads,
        }))
    }

    /// The variant `Transfer` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn transfer(server: i32) -> Option<Self> {
        let valid = (0..=1).contains(&server);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::Transfer {
            server: narrow(server),
        }))
    }

    /// The variant `Holds` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn holds(server: i32) -> Option<Self> {
        let valid = (0..=1).contains(&server);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::Holds {
            server: narrow(server),
        }))
    }

    /// The variant `Abort`.
    #[must_use]
    pub fn abort() -> Self {
        Self(LocalEventCase::Abort)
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
