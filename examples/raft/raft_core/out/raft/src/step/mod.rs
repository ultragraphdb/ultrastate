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
// Content:    sha256 740fe94d23d682e0c34524c3855a2b35ce70e690a686d91294ef7af4d9dc39fb

//! `step`: a node's next state and outgoing message for one event, one module per event.

mod append_entries;
mod append_entries_response;
mod client_request;
mod request_vote;
mod request_vote_response;
mod restart;
mod timeout;
use crate::{Event, EventCase, Node, NodeOut};
pub(crate) use append_entries::step_append_entries;
pub(crate) use append_entries_response::step_append_entries_response;
pub(crate) use client_request::step_client_request;
pub(crate) use request_vote::step_request_vote;
pub(crate) use request_vote_response::step_request_vote_response;
pub(crate) use restart::step_restart;
pub(crate) use timeout::step_timeout;

/// From `Step` (RaftServer.tla:165).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event(EventCase::Timeout) => step_timeout(s),
        Event(EventCase::RequestVote {
            term: e_term,
            candidate_id: e_candidate_id,
            last_log_index: e_last_log_index,
            last_log_term: e_last_log_term,
            ..
        }) => step_request_vote(s, e_term, e_candidate_id, e_last_log_index, e_last_log_term),
        Event(EventCase::RequestVoteResponse {
            from: e_from,
            term: e_term,
            vote_granted: e_vote_granted,
            ..
        }) => step_request_vote_response(s, e_from, e_term, e_vote_granted),
        Event(EventCase::ClientRequest { v: e_v }) => step_client_request(s, e_v),
        Event(EventCase::AppendEntries {
            term: e_term,
            leader_id: e_leader_id,
            prev_log_index: e_prev_log_index,
            prev_log_term: e_prev_log_term,
            entries: e_entries,
            leader_commit: e_leader_commit,
            ..
        }) => step_append_entries(
            s,
            e_term,
            e_leader_id,
            e_prev_log_index,
            e_prev_log_term,
            e_entries,
            e_leader_commit,
        ),
        Event(EventCase::AppendEntriesResponse {
            from: e_from,
            term: e_term,
            success: e_success,
            match_index: e_match_index,
            ..
        }) => step_append_entries_response(s, e_from, e_term, e_success, e_match_index),
        Event(EventCase::Restart) => step_restart(s),
    }
}
