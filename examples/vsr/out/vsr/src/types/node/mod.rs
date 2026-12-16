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
// Content:    sha256 e1ed2f1a033b5a4c7a7f601e42cd71af2919cd8127f84fb21761b7ec237ad746

//! The type `Node`.

use crate::{narrow, Int, IntSeq1, Set, Status};

/// `Node` (VsrReplica.tla:48).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    /// `me` (VsrReplica.tla:48).
    pub(crate) me: Int,
    /// `nonce` (VsrReplica.tla:50).
    pub(crate) nonce: Int,
    /// `view` (VsrReplica.tla:53).
    pub(crate) view: Int,
    /// `status` (VsrReplica.tla:53).
    pub(crate) status: Status,
    /// `log` (VsrReplica.tla:53).
    pub(crate) log: IntSeq1,
    /// `commit` (VsrReplica.tla:53).
    pub(crate) commit: Int,
    /// `lastNormal` (VsrReplica.tla:55).
    pub(crate) last_normal: Int,
    /// `acked` (VsrReplica.tla:57).
    pub(crate) acked: [Int; 3],
    /// `svcFrom` (VsrReplica.tla:59).
    pub(crate) svc_from: Set,
    /// `dvcFrom` (VsrReplica.tla:62).
    pub(crate) dvc_from: Set,
    /// `dvcLog` (VsrReplica.tla:62).
    pub(crate) dvc_log: IntSeq1,
    /// `dvcNormal` (VsrReplica.tla:62).
    pub(crate) dvc_normal: Int,
    /// `dvcCommit` (VsrReplica.tla:63).
    pub(crate) dvc_commit: Int,
    /// `recFrom` (VsrReplica.tla:66).
    pub(crate) rec_from: Set,
    /// `recView` (VsrReplica.tla:66).
    pub(crate) rec_view: Int,
    /// `recLog` (VsrReplica.tla:66).
    pub(crate) rec_log: IntSeq1,
    /// `recCommit` (VsrReplica.tla:67).
    pub(crate) rec_commit: Int,
}

impl Node {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    #[expect(clippy::too_many_arguments, reason = "a parameter per field")]
    pub fn try_new(
        me: i32,
        nonce: i32,
        view: i32,
        status: Status,
        log: IntSeq1,
        commit: i32,
        last_normal: i32,
        acked: [Int; 3],
        svc_from: Set,
        dvc_from: Set,
        dvc_log: IntSeq1,
        dvc_normal: i32,
        dvc_commit: i32,
        rec_from: Set,
        rec_view: i32,
        rec_log: IntSeq1,
        rec_commit: i32,
    ) -> Option<Self> {
        let valid = (0..=2).contains(&me)
            && (0..=1).contains(&nonce)
            && (0..=1).contains(&view)
            && (0..=1).contains(&commit)
            && (0..=1).contains(&last_normal)
            && acked
                .iter()
                .all(|&item0| (0..=1).contains(&i32::from(item0)))
            && (svc_from & !7) == 0
            && (dvc_from & !7) == 0
            && (-1..=1).contains(&dvc_normal)
            && (0..=1).contains(&dvc_commit)
            && (rec_from & !7) == 0
            && (-1..=1).contains(&rec_view)
            && (-1..=1).contains(&rec_commit);
        if !valid {
            return None;
        }
        Some(Self {
            me: narrow(me),
            nonce: narrow(nonce),
            view: narrow(view),
            status,
            log,
            commit: narrow(commit),
            last_normal: narrow(last_normal),
            acked,
            svc_from,
            dvc_from,
            dvc_log,
            dvc_normal: narrow(dvc_normal),
            dvc_commit: narrow(dvc_commit),
            rec_from,
            rec_view: narrow(rec_view),
            rec_log,
            rec_commit: narrow(rec_commit),
        })
    }

    /// `me` (VsrReplica.tla:48).
    #[must_use]
    pub fn me(&self) -> i32 {
        i32::from(self.me)
    }

    /// `nonce` (VsrReplica.tla:50).
    #[must_use]
    pub fn nonce(&self) -> i32 {
        i32::from(self.nonce)
    }

    /// `view` (VsrReplica.tla:53).
    #[must_use]
    pub fn view(&self) -> i32 {
        i32::from(self.view)
    }

    /// `status` (VsrReplica.tla:53).
    #[must_use]
    pub fn status(&self) -> Status {
        self.status
    }

    /// `log` (VsrReplica.tla:53).
    #[must_use]
    pub fn log(&self) -> IntSeq1 {
        self.log
    }

    /// `commit` (VsrReplica.tla:53).
    #[must_use]
    pub fn commit(&self) -> i32 {
        i32::from(self.commit)
    }

    /// `lastNormal` (VsrReplica.tla:55).
    #[must_use]
    pub fn last_normal(&self) -> i32 {
        i32::from(self.last_normal)
    }

    /// `acked` (VsrReplica.tla:57).
    #[must_use]
    pub fn acked(&self) -> [Int; 3] {
        self.acked
    }

    /// `svcFrom` (VsrReplica.tla:59).
    #[must_use]
    pub fn svc_from(&self) -> Set {
        self.svc_from
    }

    /// `dvcFrom` (VsrReplica.tla:62).
    #[must_use]
    pub fn dvc_from(&self) -> Set {
        self.dvc_from
    }

    /// `dvcLog` (VsrReplica.tla:62).
    #[must_use]
    pub fn dvc_log(&self) -> IntSeq1 {
        self.dvc_log
    }

    /// `dvcNormal` (VsrReplica.tla:62).
    #[must_use]
    pub fn dvc_normal(&self) -> i32 {
        i32::from(self.dvc_normal)
    }

    /// `dvcCommit` (VsrReplica.tla:63).
    #[must_use]
    pub fn dvc_commit(&self) -> i32 {
        i32::from(self.dvc_commit)
    }

    /// `recFrom` (VsrReplica.tla:66).
    #[must_use]
    pub fn rec_from(&self) -> Set {
        self.rec_from
    }

    /// `recView` (VsrReplica.tla:66).
    #[must_use]
    pub fn rec_view(&self) -> i32 {
        i32::from(self.rec_view)
    }

    /// `recLog` (VsrReplica.tla:66).
    #[must_use]
    pub fn rec_log(&self) -> IntSeq1 {
        self.rec_log
    }

    /// `recCommit` (VsrReplica.tla:67).
    #[must_use]
    pub fn rec_commit(&self) -> i32 {
        i32::from(self.rec_commit)
    }
}
