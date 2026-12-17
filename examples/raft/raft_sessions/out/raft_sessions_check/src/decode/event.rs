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
// Content:    sha256 f6fb54f5fe060a1ff5acca9f35033af480a0a92e32ed509fd5285ad18e1e7f30

//! The inverse of α of `Event` (RaftSessions.tla:49): the record of its tag and fields, through
//! the checked constructor of its tag.

use raft_sessions::Event;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Event {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Event")? {
            "Apply" => apply_variant(value),
            "Ship" => ship_variant(value),
            "Restart" => restart_variant(value),
            "Snapshot" => snapshot_variant(value),
            _ => Err(DecodeError::new("Event", value, "a tag the type lacks")),
        }
    }
}

/// The variant `Apply` of its record `value`, through `Event::apply`.
fn apply_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1] = record(value, "Event", ["tag", "client", "serial"])?;
    Event::apply(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Ship` of its record `value`, through `Event::ship`.
fn ship_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "to"])?;
    Event::ship(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Restart` of its record `value`, through `Event::restart`.
fn restart_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::restart())
}

/// The variant `Snapshot` of its record `value`, through `Event::snapshot`.
fn snapshot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Event", ["tag", "to", "at", "last"])?;
    Event::snapshot(i32::decode(&x0)?, i32::decode(&x1)?, Decode::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}
