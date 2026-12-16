// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 81772c5088980d7ef462a1f7d6e87b331507a00f12ecc5c1c05f2b924327ab12

//! The type `LocalEvent`.

mod local_event_case;
mod local_event_debug;
use crate::narrow;
pub use local_event_case::LocalEventCase;

/// `LocalEvent` (VsrReplica.tla:82): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalEvent(pub(crate) LocalEventCase);

impl LocalEvent {
    /// The variant `ClientRequest` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn client_request(op: i32) -> Option<Self> {
        let valid = (0..=1).contains(&op);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::ClientRequest { op: narrow(op) }))
    }

    /// The variant `Timeout`.
    #[must_use]
    pub fn timeout() -> Self {
        Self(LocalEventCase::Timeout)
    }

    /// The variant `SendCommit`.
    #[must_use]
    pub fn send_commit() -> Self {
        Self(LocalEventCase::SendCommit)
    }

    /// The variant `SendDoViewChange`.
    #[must_use]
    pub fn send_do_view_change() -> Self {
        Self(LocalEventCase::SendDoViewChange)
    }

    /// The variant `Crash`.
    #[must_use]
    pub fn crash() -> Self {
        Self(LocalEventCase::Crash)
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> LocalEventCase {
        self.0
    }
}
