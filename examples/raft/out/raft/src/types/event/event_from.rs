// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:47:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 7a4bc257716eec3bf1da0e03e67465dc31589a402b74ebbb5426e540c65f7740
// Commit:     6eb8b1d88552 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/MCRaftCluster.cfg examples/raft/out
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
