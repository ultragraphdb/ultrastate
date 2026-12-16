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
// Content:    sha256 ab8fe8881c8757b9a2a9194c5a682b1481720090bf89a4f1c0cff20b39937c32

//! The type `Message`.

mod message_case;
mod message_debug;
mod message_index;
use crate::{narrow, IntSeq1};
pub use message_case::MessageCase;

/// `Message` (VsrReplica.tla:69): a value of one of its variants, built by the checked constructor
/// of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Message(pub(crate) MessageCase);

impl Message {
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
        Some(Self(MessageCase::Prepare {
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
        Some(Self(MessageCase::PrepareOk {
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
        Some(Self(MessageCase::Commit {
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
        Some(Self(MessageCase::StartViewChange {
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
        Some(Self(MessageCase::DoViewChange {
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
        Some(Self(MessageCase::StartView {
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
        Some(Self(MessageCase::Recovery {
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
        Some(Self(MessageCase::RecoveryResponse {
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
    pub fn case(self) -> MessageCase {
        self.0
    }
}
