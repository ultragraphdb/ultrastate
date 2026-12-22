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
// Content:    sha256 b8c37bf50164f7945bf38364433703021a09c4fd21d9a8d5b10a2429cb56e921

//! The inverse of α of `LocalEvent` (RaftServer.tla:56): the record of its tag and fields, through
//! the checked constructor of its tag.

use raft::LocalEvent;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for LocalEvent {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "LocalEvent")? {
            "Timeout" => timeout_variant(value),
            "Restart" => restart_variant(value),
            "ClientRequest" => client_request_variant(value),
            _ => Err(DecodeError::new(
                "LocalEvent",
                value,
                "a tag the type lacks",
            )),
        }
    }
}

/// The variant `Timeout` of its record `value`, through `LocalEvent::timeout`.
fn timeout_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::timeout())
}

/// The variant `Restart` of its record `value`, through `LocalEvent::restart`.
fn restart_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::restart())
}

/// The variant `ClientRequest` of its record `value`, through `LocalEvent::client_request`.
fn client_request_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "v"])?;
    LocalEvent::client_request(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("LocalEvent", value, "a field outside its set"))
}
