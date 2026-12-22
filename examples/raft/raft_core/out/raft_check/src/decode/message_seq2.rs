// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 83b1360c509cd4e4858f367ebd64387bad18d671c256b818ecc039b5808f65f4

//! The inverse of α of `MessageSeq2` (RaftServer.tla:64): the sequence of its items, through
//! `MessageSeq2::try_from_items`.

use raft::{Message, MessageSeq2};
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
