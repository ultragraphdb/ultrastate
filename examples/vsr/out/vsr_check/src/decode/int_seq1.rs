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
// Content:    sha256 079c641cfe5513161cbf1e9a8a10bcd645da694ebef0f43748c3435640285ee6

//! The inverse of α of `IntSeq1` (VsrReplica.tla:53): the sequence of its items, through
//! `IntSeq1::try_from_items`.

use ultrastate_tla::Value;
use vsr::IntSeq1;

use super::items;
use crate::{Decode, DecodeError};

impl Decode for IntSeq1 {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let items = items(value, "IntSeq1")?
            .iter()
            .map(<i32 as Decode>::decode)
            .collect::<Result<Vec<_>, _>>()?;
        IntSeq1::try_from_items(items).ok_or_else(|| {
            DecodeError::new(
                "IntSeq1",
                value,
                "more items than it holds or one outside its set",
            )
        })
    }
}
