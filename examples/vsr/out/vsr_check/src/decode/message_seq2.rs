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
// Content:    sha256 950492c5d6b8d4e626b0106105cabea407a354f404b9422fb4a1a316b6440b4d

//! The inverse of α of `MessageSeq2` (VsrReplica.tla:88): the sequence of its items, through
//! `MessageSeq2::try_from_items`.

use ultrastate_tla::Value;
use vsr::{Message, MessageSeq2};

use super::items;
use crate::{Decode, DecodeError};

impl Decode for MessageSeq2 {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let items = items(value, "MessageSeq2")?
            .iter()
            .map(<Message as Decode>::decode)
            .collect::<Result<Vec<_>, _>>()?;
        MessageSeq2::try_from_items(items).ok_or_else(|| {
            DecodeError::new(
                "MessageSeq2",
                value,
                "more items than it holds or one outside its set",
            )
        })
    }
}
