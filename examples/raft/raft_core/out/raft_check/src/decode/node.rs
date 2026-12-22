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
// Content:    sha256 226d33bca78ac15f63efc3ce29ea19b54ad3e52b56b5c786b3c83094c8fe3408

//! The inverse of α of `Node` (RaftServer.tla:37): its record, through `Node::try_new`.

use raft::Node;
use ultrastate_tla::Value;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for Node {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1, x2, x3, x4, x5, x6, x7, x8] = record(
            value,
            "Node",
            [
                "me",
                "currentTerm",
                "votedFor",
                "log",
                "state",
                "commitIndex",
                "votesGranted",
                "nextIndex",
                "matchIndex",
            ],
        )?;
        Node::try_new(
            i32::decode(&x0)?,
            i32::decode(&x1)?,
            i32::decode(&x2)?,
            Decode::decode(&x3)?,
            Decode::decode(&x4)?,
            i32::decode(&x5)?,
            Decode::decode(&x6)?,
            Decode::decode(&x7)?,
            Decode::decode(&x8)?,
        )
        .ok_or_else(|| DecodeError::new("Node", value, "a field outside its set"))
    }
}
