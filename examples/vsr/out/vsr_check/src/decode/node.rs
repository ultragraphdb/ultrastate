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
// Content:    sha256 b6942417edb2344e9b5b4be2e101403678b4919c8010d076b9e9c2a0293cc96c

//! The inverse of α of `Node` (VsrReplica.tla:48): its record, through `Node::try_new`.

use ultrastate_tla::Value;
use vsr::Node;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for Node {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11, x12, x13, x14, x15, x16] = record(
            value,
            "Node",
            [
                "me",
                "nonce",
                "view",
                "status",
                "log",
                "commit",
                "lastNormal",
                "acked",
                "svcFrom",
                "dvcFrom",
                "dvcLog",
                "dvcNormal",
                "dvcCommit",
                "recFrom",
                "recView",
                "recLog",
                "recCommit",
            ],
        )?;
        Node::try_new(
            i32::decode(&x0)?,
            i32::decode(&x1)?,
            i32::decode(&x2)?,
            Decode::decode(&x3)?,
            Decode::decode(&x4)?,
            i32::decode(&x5)?,
            i32::decode(&x6)?,
            Decode::decode(&x7)?,
            Decode::decode(&x8)?,
            Decode::decode(&x9)?,
            Decode::decode(&x10)?,
            i32::decode(&x11)?,
            i32::decode(&x12)?,
            Decode::decode(&x13)?,
            i32::decode(&x14)?,
            Decode::decode(&x15)?,
            i32::decode(&x16)?,
        )
        .ok_or_else(|| DecodeError::new("Node", value, "a field outside its set"))
    }
}
