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
// Content:    sha256 e6f15c53d089d043e334a49bed72febb8321281aed2e31f9ea07f881db688a0f

//! The inverse of α of `Event` (RaftServer.tla:60): the record of its tag and fields, through the
//! checked constructor of its tag.

use raft::Event;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Event {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Event")? {
            "Timeout" => timeout_variant(value),
            "Restart" => restart_variant(value),
            "ClientRequest" => client_request_variant(value),
            "RequestVote" => request_vote_variant(value),
            "RequestVoteResponse" => request_vote_response_variant(value),
            "AppendEntries" => append_entries_variant(value),
            "AppendEntriesResponse" => append_entries_response_variant(value),
            _ => Err(DecodeError::new("Event", value, "a tag the type lacks")),
        }
    }
}

/// The variant `Timeout` of its record `value`, through `Event::timeout`.
fn timeout_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::timeout())
}

/// The variant `Restart` of its record `value`, through `Event::restart`.
fn restart_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::restart())
}

/// The variant `ClientRequest` of its record `value`, through `Event::client_request`.
fn client_request_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "v"])?;
    Event::client_request(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `RequestVote` of its record `value`, through `Event::request_vote`.
fn request_vote_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3, x4] = record(
        value,
        "Event",
        [
            "tag",
            "to",
            "term",
            "candidateId",
            "lastLogIndex",
            "lastLogTerm",
        ],
    )?;
    Event::request_vote(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `RequestVoteResponse` of its record `value`, through `Event::request_vote_response`.
fn request_vote_response_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3] = record(value, "Event", ["tag", "to", "from", "term", "voteGranted"])?;
    Event::request_vote_response(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        Decode::decode(&x3)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `AppendEntries` of its record `value`, through `Event::append_entries`.
fn append_entries_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3, x4, x5, x6] = record(
        value,
        "Event",
        [
            "tag",
            "to",
            "term",
            "leaderId",
            "prevLogIndex",
            "prevLogTerm",
            "entries",
            "leaderCommit",
        ],
    )?;
    Event::append_entries(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
        Decode::decode(&x5)?,
        i32::decode(&x6)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `AppendEntriesResponse` of its record `value`, through `Event::append_entries_response`.
fn append_entries_response_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3, x4] = record(
        value,
        "Event",
        ["tag", "to", "from", "term", "success", "matchIndex"],
    )?;
    Event::append_entries_response(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        Decode::decode(&x3)?,
        i32::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}
