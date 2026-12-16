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
// Content:    sha256 64a9567a4c13b4dbd8ce6d7f8d678ca6042b94b791d0ff168829c479340d65f8

//! The variants of `Event` and their fields.

use crate::{EntrySeq1, Int};

/// The variants of `Event` (RaftServer.tla:60) and their fields, as `Event::case` gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventCase {
    /// `tag = "Timeout"`.
    Timeout,
    /// `tag = "Restart"`.
    Restart,
    /// `tag = "ClientRequest"`.
    ClientRequest {
        /// `v` (RaftServer.tla:58).
        v: Int,
    },
    /// `tag = "RequestVote"`.
    RequestVote {
        /// `to` (RaftServer.tla:46).
        to: Int,
        /// `term` (RaftServer.tla:46).
        term: Int,
        /// `candidateId` (RaftServer.tla:46).
        candidate_id: Int,
        /// `lastLogIndex` (RaftServer.tla:47).
        last_log_index: Int,
        /// `lastLogTerm` (RaftServer.tla:47).
        last_log_term: Int,
    },
    /// `tag = "RequestVoteResponse"`.
    RequestVoteResponse {
        /// `to` (RaftServer.tla:48).
        to: Int,
        /// `from` (RaftServer.tla:48).
        from: Int,
        /// `term` (RaftServer.tla:48).
        term: Int,
        /// `voteGranted` (RaftServer.tla:49).
        vote_granted: bool,
    },
    /// `tag = "AppendEntries"`.
    AppendEntries {
        /// `to` (RaftServer.tla:50).
        to: Int,
        /// `term` (RaftServer.tla:50).
        term: Int,
        /// `leaderId` (RaftServer.tla:50).
        leader_id: Int,
        /// `prevLogIndex` (RaftServer.tla:51).
        prev_log_index: Int,
        /// `prevLogTerm` (RaftServer.tla:51).
        prev_log_term: Int,
        /// `entries` (RaftServer.tla:51).
        entries: EntrySeq1,
        /// `leaderCommit` (RaftServer.tla:52).
        leader_commit: Int,
    },
    /// `tag = "AppendEntriesResponse"`.
    AppendEntriesResponse {
        /// `to` (RaftServer.tla:53).
        to: Int,
        /// `from` (RaftServer.tla:53).
        from: Int,
        /// `term` (RaftServer.tla:53).
        term: Int,
        /// `success` (RaftServer.tla:54).
        success: bool,
        /// `matchIndex` (RaftServer.tla:54).
        match_index: Int,
    },
}
