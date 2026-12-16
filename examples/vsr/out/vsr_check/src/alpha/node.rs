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
// Content:    sha256 fc934f2d34b2414427be78549d872ebccc981a9342d057c30aee1f14ce438a20

//! α of `Node` (VsrReplica.tla:48): the record of its fields.

use ultrastate_tla::{Oracle, OracleError, Value};
use vsr::Node;

use crate::Alpha;

impl Alpha for Node {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        Ok(oracle.record(vec![
            ("me", self.me().alpha(oracle)?),
            ("nonce", self.nonce().alpha(oracle)?),
            ("view", self.view().alpha(oracle)?),
            ("status", self.status().alpha(oracle)?),
            ("log", self.log().alpha(oracle)?),
            ("commit", self.commit().alpha(oracle)?),
            ("lastNormal", self.last_normal().alpha(oracle)?),
            ("acked", self.acked().alpha(oracle)?),
            ("svcFrom", self.svc_from().alpha(oracle)?),
            ("dvcFrom", self.dvc_from().alpha(oracle)?),
            ("dvcLog", self.dvc_log().alpha(oracle)?),
            ("dvcNormal", self.dvc_normal().alpha(oracle)?),
            ("dvcCommit", self.dvc_commit().alpha(oracle)?),
            ("recFrom", self.rec_from().alpha(oracle)?),
            ("recView", self.rec_view().alpha(oracle)?),
            ("recLog", self.rec_log().alpha(oracle)?),
            ("recCommit", self.rec_commit().alpha(oracle)?),
        ]))
    }
}
