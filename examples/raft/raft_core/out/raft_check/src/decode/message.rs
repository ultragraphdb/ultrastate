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
// Content:    sha256 73e88035f6b1a9f01cf63b24ac7a5b795440baec4bc1f0be094973e997bb2887

//! The inverse of α of `Message` (RaftServer.tla:45): the record of its tag and fields, through
//! the checked constructor of its tag.

use raft::Message;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Message {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Message")? {
            "RequestVote" => request_vote_variant(value),
            "RequestVoteResponse" => request_vote_response_variant(value),
            "AppendEntries" => append_entries_variant(value),
            "AppendEntriesResponse" => append_entries_response_variant(value),
            _ => Err(DecodeError::new("Message", value, "a tag the type lacks")),
        }
    }
}

/// The variant `RequestVote` of its record `value`, through `Message::request_vote`.
fn request_vote_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4] = record(
        value,
        "Message",
        [
            "tag",
            "to",
            "term",
            "candidateId",
            "lastLogIndex",
            "lastLogTerm",
        ],
    )?;
    Message::request_vote(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `RequestVoteResponse` of its record `value`, through `Message::request_vote_response`.
fn request_vote_response_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3] = record(
        value,
        "Message",
        ["tag", "to", "from", "term", "voteGranted"],
    )?;
    Message::request_vote_response(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        Decode::decode(&x3)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `AppendEntries` of its record `value`, through `Message::append_entries`.
fn append_entries_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4, x5, x6] = record(
        value,
        "Message",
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
    Message::append_entries(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
        Decode::decode(&x5)?,
        i32::decode(&x6)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `AppendEntriesResponse` of its record `value`, through `Message::append_entries_response`.
fn append_entries_response_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4] = record(
        value,
        "Message",
        ["tag", "to", "from", "term", "success", "matchIndex"],
    )?;
    Message::append_entries_response(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        Decode::decode(&x3)?,
        i32::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}
