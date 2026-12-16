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
// Content:    sha256 217eb3d0454c4289af776f6d2c379b9812aa405ace38084efacf9cc0667d1645

//! The type `Commitment`.

use crate::{narrow, Int};

/// `Commitment` (VsrCluster.tla:21).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Commitment {
    /// `op` (VsrCluster.tla:21).
    pub(crate) op: Int,
    /// `view` (VsrCluster.tla:21).
    pub(crate) view: Int,
}

impl Commitment {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new(op: i32, view: i32) -> Option<Self> {
        let valid = (0..=1).contains(&op) && (0..=1).contains(&view);
        if !valid {
            return None;
        }
        Some(Self {
            op: narrow(op),
            view: narrow(view),
        })
    }

    /// `op` (VsrCluster.tla:21).
    #[must_use]
    pub fn op(&self) -> i32 {
        i32::from(self.op)
    }

    /// `view` (VsrCluster.tla:21).
    #[must_use]
    pub fn view(&self) -> i32 {
        i32::from(self.view)
    }
}
