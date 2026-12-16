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
// Content:    sha256 5744476fb0d48c5f940e8eb7d46e8530bab08c9f9be5b6a149902331b1e01758

//! The type `Event`.

mod event_case;
mod event_debug;
mod event_from;
use crate::{narrow, IntSeq1};
pub use event_case::EventCase;

/// `Event` (VsrReplica.tla:86): a value of one of its variants, built by the checked constructor of
/// its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Event(pub(crate) EventCase);

impl Event {
    /// The variant `ClientRequest` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn client_request(op: i32) -> Option<Self> {
        let valid = (0..=1).contains(&op);
        if !valid {
            return None;
        }
        Some(Self(EventCase::ClientRequest { op: narrow(op) }))
    }

    /// The variant `Timeout`.
    #[must_use]
    pub fn timeout() -> Self {
        Self(EventCase::Timeout)
    }

    /// The variant `SendCommit`.
    #[must_use]
    pub fn send_commit() -> Self {
        Self(EventCase::SendCommit)
    }

    /// The variant `SendDoViewChange`.
    #[must_use]
    pub fn send_do_view_change() -> Self {
        Self(EventCase::SendDoViewChange)
    }

    /// The variant `Crash`.
    #[must_use]
    pub fn crash() -> Self {
        Self(EventCase::Crash)
    }

    /// The variant `Prepare` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn prepare(to: i32, v: i32, op: i32, n: i32, k: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=1).contains(&v)
            && (0..=1).contains(&op)
            && n == 1
            && (0..=1).contains(&k);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Prepare {
            to: narrow(to),
            v: narrow(v),
            op: narrow(op),
            n: narrow(n),
            k: narrow(k),
        }))
    }

    /// The variant `PrepareOk` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn prepare_ok(to: i32, v: i32, n: i32, i: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&v) && n == 1 && (0..=2).contains(&i);
        if !valid {
            return None;
        }
        Some(Self(EventCase::PrepareOk {
            to: narrow(to),
            v: narrow(v),
            n: narrow(n),
            i: narrow(i),
        }))
    }

    /// The variant `Commit` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn commit(to: i32, v: i32, k: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&v) && (0..=1).contains(&k);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Commit {
            to: narrow(to),
            v: narrow(v),
            k: narrow(k),
        }))
    }

    /// The variant `StartViewChange` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn start_view_change(to: i32, v: i32, i: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&v) && (0..=2).contains(&i);
        if !valid {
            return None;
        }
        Some(Self(EventCase::StartViewChange {
            to: narrow(to),
            v: narrow(v),
            i: narrow(i),
        }))
    }

    /// The variant `DoViewChange` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn do_view_change(to: i32, v: i32, l: IntSeq1, vn: i32, k: i32, i: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=1).contains(&v)
            && (0..=1).contains(&vn)
            && (0..=1).contains(&k)
            && (0..=2).contains(&i);
        if !valid {
            return None;
        }
        Some(Self(EventCase::DoViewChange {
            to: narrow(to),
            v: narrow(v),
            l,
            vn: narrow(vn),
            k: narrow(k),
            i: narrow(i),
        }))
    }

    /// The variant `StartView` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn start_view(to: i32, v: i32, l: IntSeq1, k: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&v) && (0..=1).contains(&k);
        if !valid {
            return None;
        }
        Some(Self(EventCase::StartView {
            to: narrow(to),
            v: narrow(v),
            l,
            k: narrow(k),
        }))
    }

    /// The variant `Recovery` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn recovery(to: i32, i: i32, x: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=2).contains(&i) && x == 1;
        if !valid {
            return None;
        }
        Some(Self(EventCase::Recovery {
            to: narrow(to),
            i: narrow(i),
            x: narrow(x),
        }))
    }

    /// The variant `RecoveryResponse` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn recovery_response(to: i32, v: i32, x: i32, l: IntSeq1, k: i32, j: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=1).contains(&v)
            && x == 1
            && (-1..=1).contains(&k)
            && (0..=2).contains(&j);
        if !valid {
            return None;
        }
        Some(Self(EventCase::RecoveryResponse {
            to: narrow(to),
            v: narrow(v),
            x: narrow(x),
            l,
            k: narrow(k),
            j: narrow(j),
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> EventCase {
        self.0
    }
}
