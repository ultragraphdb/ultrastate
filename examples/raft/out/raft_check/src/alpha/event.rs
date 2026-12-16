// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:20 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/config/MCRaftCluster.cfg examples/raft/out
// Content:    sha256 37a0d69ab8567d8ac9e1dde8a4c5058734362819b4d51753b3f7c3d7d0312551

//! α of `Event` (RaftServer.tla:60): the record of its tag and fields.

use raft::{EntrySeq1, Event, EventCase, Int};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Event {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            EventCase::Timeout => timeout_record(oracle),
            EventCase::Restart => restart_record(oracle),
            EventCase::ClientRequest { v } => client_request_record(oracle, v),
            EventCase::RequestVote {
                to,
                term,
                candidate_id,
                last_log_index,
                last_log_term,
            } => request_vote_record(
                oracle,
                (to, term, candidate_id, last_log_index, last_log_term),
            ),
            EventCase::RequestVoteResponse {
                to,
                from,
                term,
                vote_granted,
            } => request_vote_response_record(oracle, (to, from, term, vote_granted)),
            EventCase::AppendEntries {
                to,
                term,
                leader_id,
                prev_log_index,
                prev_log_term,
                entries,
                leader_commit,
            } => append_entries_record(
                oracle,
                (
                    to,
                    term,
                    leader_id,
                    prev_log_index,
                    prev_log_term,
                    entries,
                    leader_commit,
                ),
            ),
            EventCase::AppendEntriesResponse {
                to,
                from,
                term,
                success,
                match_index,
            } => append_entries_response_record(oracle, (to, from, term, success, match_index)),
        }
    }
}

/// The record of the variant `Timeout`.
fn timeout_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", Value::str("Timeout"))]))
}

/// The record of the variant `Restart`.
fn restart_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", Value::str("Restart"))]))
}

/// The record of the variant `ClientRequest`.
fn client_request_record(oracle: &Oracle, v: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("ClientRequest")),
        ("v", v.alpha(oracle)?),
    ]))
}

/// The record of the variant `RequestVote`.
fn request_vote_record(
    oracle: &Oracle,
    (to, term, candidate_id, last_log_index, last_log_term): (Int, Int, Int, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("RequestVote")),
        ("to", to.alpha(oracle)?),
        ("term", term.alpha(oracle)?),
        ("candidateId", candidate_id.alpha(oracle)?),
        ("lastLogIndex", last_log_index.alpha(oracle)?),
        ("lastLogTerm", last_log_term.alpha(oracle)?),
    ]))
}

/// The record of the variant `RequestVoteResponse`.
fn request_vote_response_record(
    oracle: &Oracle,
    (to, from, term, vote_granted): (Int, Int, Int, bool),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("RequestVoteResponse")),
        ("to", to.alpha(oracle)?),
        ("from", from.alpha(oracle)?),
        ("term", term.alpha(oracle)?),
        ("voteGranted", vote_granted.alpha(oracle)?),
    ]))
}

/// The record of the variant `AppendEntries`.
fn append_entries_record(
    oracle: &Oracle,
    (to, term, leader_id, prev_log_index, prev_log_term, entries, leader_commit): (
        Int,
        Int,
        Int,
        Int,
        Int,
        EntrySeq1,
        Int,
    ),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("AppendEntries")),
        ("to", to.alpha(oracle)?),
        ("term", term.alpha(oracle)?),
        ("leaderId", leader_id.alpha(oracle)?),
        ("prevLogIndex", prev_log_index.alpha(oracle)?),
        ("prevLogTerm", prev_log_term.alpha(oracle)?),
        ("entries", entries.alpha(oracle)?),
        ("leaderCommit", leader_commit.alpha(oracle)?),
    ]))
}

/// The record of the variant `AppendEntriesResponse`.
fn append_entries_response_record(
    oracle: &Oracle,
    (to, from, term, success, match_index): (Int, Int, Int, bool, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("AppendEntriesResponse")),
        ("to", to.alpha(oracle)?),
        ("from", from.alpha(oracle)?),
        ("term", term.alpha(oracle)?),
        ("success", success.alpha(oracle)?),
        ("matchIndex", match_index.alpha(oracle)?),
    ]))
}
