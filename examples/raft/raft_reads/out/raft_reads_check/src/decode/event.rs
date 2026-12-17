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
// Content:    sha256 71b258772c2cae6200d7521b29e0dc68680e38a759a30bb125dcbdc402d8736c

//! The inverse of α of `Event` (RaftReads.tla:47): the record of its tag and fields, through the
//! checked constructor of its tag.

use raft_reads::Event;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Event {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Event")? {
            "Raft" => raft_variant(value),
            "Ask" => ask_variant(value),
            "Restart" => restart_variant(value),
            "Check" => check_variant(value),
            "Answer" => answer_variant(value),
            _ => Err(DecodeError::new("Event", value, "a tag the type lacks")),
        }
    }
}

/// The variant `Raft` of its record `value`, through `Event::raft`.
fn raft_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1] = record(value, "Event", ["tag", "term", "ready"])?;
    Event::raft(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Ask` of its record `value`, through `Event::ask`.
fn ask_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::ask())
}

/// The variant `Restart` of its record `value`, through `Event::restart`.
fn restart_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::restart())
}

/// The variant `Check` of its record `value`, through `Event::check`.
fn check_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3] = record(value, "Event", ["tag", "to", "from", "term", "read"])?;
    Event::check(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Answer` of its record `value`, through `Event::answer`.
fn answer_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3] = record(value, "Event", ["tag", "to", "from", "term", "read"])?;
    Event::answer(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}
