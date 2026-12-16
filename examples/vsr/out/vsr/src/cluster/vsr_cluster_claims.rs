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
// Content:    sha256 2ec77bb03ae43392d7f722696ee20a73b1a804a74a11062fdc42fef528c04c75

//! The claims of `VsrCluster`.

use crate::{at, min, Status, VsrCluster, MAX_LOG, REPLICA};

impl VsrCluster {
    /// `CommitInLog` (VsrCluster.tla:63).
    #[must_use]
    pub fn commit_in_log(&self) -> bool {
        REPLICA
            .iter()
            .copied()
            .all(|i| i32::from(at(&self.nodes, i).commit) <= at(&self.nodes, i).log.len())
    }

    /// `CommittedAgree` (VsrCluster.tla:67).
    #[must_use]
    pub fn committed_agree(&self) -> bool {
        REPLICA.iter().copied().all(|i| {
            REPLICA.iter().copied().all(|j| {
                (1..=MAX_LOG).all(|n| {
                    !((n <= min(
                        i32::from(at(&self.nodes, i).commit),
                        at(&self.nodes, i).log.len(),
                    )) && (n
                        <= min(
                            i32::from(at(&self.nodes, j).commit),
                            at(&self.nodes, j).log.len(),
                        )))
                        || (at(&self.nodes, i).log.item(n) == at(&self.nodes, j).log.item(n))
                })
            })
        })
    }

    /// `CommittedKept` (VsrCluster.tla:75).
    #[must_use]
    pub fn committed_kept(&self) -> bool {
        REPLICA.iter().copied().all(|i| {
            (1..=self.committed.len()).all(|n| {
                !(n <= min(
                    i32::from(at(&self.nodes, i).commit),
                    at(&self.nodes, i).log.len(),
                )) || (at(&self.nodes, i).log.item(n) == i32::from(self.committed.item(n).op))
            })
        })
    }

    /// `CommittedSurvives` (VsrCluster.tla:83).
    #[must_use]
    pub fn committed_survives(&self) -> bool {
        REPLICA.iter().copied().all(|i| {
            (1..=self.committed.len()).all(|n| {
                !((at(&self.nodes, i).status == Status::Normal)
                    && (i32::from(self.committed.item(n).view)
                        < i32::from(at(&self.nodes, i).view)))
                    || ((n <= at(&self.nodes, i).log.len())
                        && (at(&self.nodes, i).log.item(n) == i32::from(self.committed.item(n).op)))
            })
        })
    }
}
