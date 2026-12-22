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
// Content:    sha256 0b0c56a52df196686659c0cf4477e80dba1654725eb84551b4073b30da76476a

//! The type `Event`.

mod event_case;
mod event_debug;
mod event_from;
use crate::{narrow, EntrySeq1};
pub use event_case::EventCase;

/// `Event` (RaftServer.tla:60): a value of one of its variants, built by the checked constructor of
/// its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Event(pub(crate) EventCase);

impl Event {
    /// The variant `Timeout`.
    #[must_use]
    pub fn timeout() -> Self {
        Self(EventCase::Timeout)
    }

    /// The variant `Restart`.
    #[must_use]
    pub fn restart() -> Self {
        Self(EventCase::Restart)
    }

    /// The variant `ClientRequest` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn client_request(v: i32) -> Option<Self> {
        let valid = v == 0;
        if !valid {
            return None;
        }
        Some(Self(EventCase::ClientRequest { v: narrow(v) }))
    }

    /// The variant `RequestVote` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn request_vote(
        to: i32,
        term: i32,
        candidate_id: i32,
        last_log_index: i32,
        last_log_term: i32,
    ) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=1).contains(&term)
            && (0..=2).contains(&candidate_id)
            && (0..=2).contains(&last_log_index)
            && (0..=1).contains(&last_log_term);
        if !valid {
            return None;
        }
        Some(Self(EventCase::RequestVote {
            to: narrow(to),
            term: narrow(term),
            candidate_id: narrow(candidate_id),
            last_log_index: narrow(last_log_index),
            last_log_term: narrow(last_log_term),
        }))
    }

    /// The variant `RequestVoteResponse` of these field values; `None` when one lies outside its
    /// set.
    #[must_use]
    pub fn request_vote_response(
        to: i32,
        from: i32,
        term: i32,
        vote_granted: bool,
    ) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=2).contains(&from) && (0..=1).contains(&term);
        if !valid {
            return None;
        }
        Some(Self(EventCase::RequestVoteResponse {
            to: narrow(to),
            from: narrow(from),
            term: narrow(term),
            vote_granted,
        }))
    }

    /// The variant `AppendEntries` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn append_entries(
        to: i32,
        term: i32,
        leader_id: i32,
        prev_log_index: i32,
        prev_log_term: i32,
        entries: EntrySeq1,
        leader_commit: i32,
    ) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=1).contains(&term)
            && (0..=2).contains(&leader_id)
            && (0..=2).contains(&prev_log_index)
            && (0..=1).contains(&prev_log_term)
            && (0..=2).contains(&leader_commit);
        if !valid {
            return None;
        }
        Some(Self(EventCase::AppendEntries {
            to: narrow(to),
            term: narrow(term),
            leader_id: narrow(leader_id),
            prev_log_index: narrow(prev_log_index),
            prev_log_term: narrow(prev_log_term),
            entries,
            leader_commit: narrow(leader_commit),
        }))
    }

    /// The variant `AppendEntriesResponse` of these field values; `None` when one lies outside its
    /// set.
    #[must_use]
    pub fn append_entries_response(
        to: i32,
        from: i32,
        term: i32,
        success: bool,
        match_index: i32,
    ) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=2).contains(&from)
            && (0..=1).contains(&term)
            && (0..=2).contains(&match_index);
        if !valid {
            return None;
        }
        Some(Self(EventCase::AppendEntriesResponse {
            to: narrow(to),
            from: narrow(from),
            term: narrow(term),
            success,
            match_index: narrow(match_index),
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> EventCase {
        self.0
    }
}
