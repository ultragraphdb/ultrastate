// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 8b2f749080adda359ece975fa9aac08a72926f3a852ee21c86dce733da63bd2b

//! The inverse of α of `Node` (RaftSessions.tla:36): its record, through `Node::try_new`.

use raft_sessions::Node;
use ultrastate_tla::Value;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for Node {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1, x2, x3] = record(value, "Node", ["me", "at", "last", "run"])?;
        Node::try_new(
            i32::decode(&x0)?,
            i32::decode(&x1)?,
            Decode::decode(&x2)?,
            Decode::decode(&x3)?,
        )
        .ok_or_else(|| DecodeError::new("Node", value, "a field outside its set"))
    }
}
