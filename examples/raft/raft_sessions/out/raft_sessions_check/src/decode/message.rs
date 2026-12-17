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
// Content:    sha256 63f59be6a739768399b625f17ea754b7eb252a2f8751100814b5a002e1b73450

//! The inverse of α of `Message` (RaftSessions.tla:43): the record of its tag and fields, through
//! the checked constructor of its tag.

use raft_sessions::Message;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Message {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Message")? {
            "Snapshot" => snapshot_variant(value),
            _ => Err(DecodeError::new("Message", value, "a tag the type lacks")),
        }
    }
}

/// The variant `Snapshot` of its record `value`, through `Message::snapshot`.
fn snapshot_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "at", "last"])?;
    Message::snapshot(i32::decode(&x0)?, i32::decode(&x1)?, Decode::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}
