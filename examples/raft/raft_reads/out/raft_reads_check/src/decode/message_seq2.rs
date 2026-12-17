// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 4600ac9fbb23b3e0010954998aebc6fd36499be0f49ffa9b6476fd5cc9913261

//! The inverse of α of `MessageSeq2` (RaftReads.tla:48): the sequence of its items, through
//! `MessageSeq2::try_from_items`.

use raft_reads::{Message, MessageSeq2};
use ultrastate_tla::Value;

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
