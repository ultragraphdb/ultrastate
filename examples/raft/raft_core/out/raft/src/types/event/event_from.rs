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
// Content:    sha256 1f7c2a504096fead1035c9def7765a4f19f4bb46e270877f96f78b0296e710c3

//! The conversions into `Event`.

use crate::{Event, EventCase, LocalEvent, LocalEventCase, Message, MessageCase};

impl From<LocalEvent> for Event {
    fn from(x: LocalEvent) -> Self {
        match x {
            LocalEvent(LocalEventCase::Timeout) => Event(EventCase::Timeout),
            LocalEvent(LocalEventCase::Restart) => Event(EventCase::Restart),
            LocalEvent(LocalEventCase::ClientRequest { v }) => {
                Event(EventCase::ClientRequest { v })
            }
        }
    }
}

impl From<Message> for Event {
    fn from(x: Message) -> Self {
        match x {
            Message(MessageCase::RequestVote {
                to,
                term,
                candidate_id,
                last_log_index,
                last_log_term,
            }) => Event(EventCase::RequestVote {
                to,
                term,
                candidate_id,
                last_log_index,
                last_log_term,
            }),
            Message(MessageCase::RequestVoteResponse {
                to,
                from,
                term,
                vote_granted,
            }) => Event(EventCase::RequestVoteResponse {
                to,
                from,
                term,
                vote_granted,
            }),
            Message(MessageCase::AppendEntries {
                to,
                term,
                leader_id,
                prev_log_index,
                prev_log_term,
                entries,
                leader_commit,
            }) => Event(EventCase::AppendEntries {
                to,
                term,
                leader_id,
                prev_log_index,
                prev_log_term,
                entries,
                leader_commit,
            }),
            Message(MessageCase::AppendEntriesResponse {
                to,
                from,
                term,
                success,
                match_index,
            }) => Event(EventCase::AppendEntriesResponse {
                to,
                from,
                term,
                success,
                match_index,
            }),
        }
    }
}
