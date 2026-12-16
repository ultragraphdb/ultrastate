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
// Content:    sha256 09f786ee4e38ac5d18c7917ede52b4fd1961bbaaf857c0eb6d481751071b1957

//! Every value of `CommitmentSeq1` (VsrCluster.tla:27), and α checked over them.

use ultrastate_tla::Oracle;
use vsr::CommitmentSeq1;

use super::combine::sequences;
use crate::AlphaCheck;

/// Checks α over every value of `CommitmentSeq1`, whose type has 5 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("CommitmentSeq1", None), 5, &values());
}

/// Every value of `CommitmentSeq1`: each sequence `try_from_items` builds of at most 2 items, one
/// more than it holds.
pub(super) fn values() -> Vec<CommitmentSeq1> {
    sequences(super::commitment::values(), 2)
        .into_iter()
        .filter_map(CommitmentSeq1::try_from_items)
        .collect()
}
