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
// Content:    sha256 c313ea86441888c434959baeec96a5ac805deabe40d8d22e1e64be813729f18c

//! The fields of `Node`, by position, and of each type α reads.

use raft::Node;

/// The name of each field of `Node` in the core and in the specification, in order.
pub(crate) const NODE_FIELDS: [(&str, &str); 9] = [
    ("me", "me"),
    ("current_term", "currentTerm"),
    ("voted_for", "votedFor"),
    ("log", "log"),
    ("state", "state"),
    ("commit_index", "commitIndex"),
    ("votes_granted", "votesGranted"),
    ("next_index", "nextIndex"),
    ("match_index", "matchIndex"),
];

/// Each struct and variant α reads, with the names of the fields it reads.
pub(crate) const TYPE_FIELDS: [(&str, &[&str]); 20] = [
    ("Entry", &["term", "val"]),
    (
        "Node",
        &[
            "me",
            "current_term",
            "voted_for",
            "log",
            "state",
            "commit_index",
            "votes_granted",
            "next_index",
            "match_index",
        ],
    ),
    ("LocalEvent", &["0"]),
    ("LocalEventCase::Timeout", &[]),
    ("LocalEventCase::Restart", &[]),
    ("LocalEventCase::ClientRequest", &["v"]),
    ("Message", &["0"]),
    (
        "MessageCase::RequestVote",
        &[
            "to",
            "term",
            "candidate_id",
            "last_log_index",
            "last_log_term",
        ],
    ),
    (
        "MessageCase::RequestVoteResponse",
        &["to", "from", "term", "vote_granted"],
    ),
    (
        "MessageCase::AppendEntries",
        &[
            "to",
            "term",
            "leader_id",
            "prev_log_index",
            "prev_log_term",
            "entries",
            "leader_commit",
        ],
    ),
    (
        "MessageCase::AppendEntriesResponse",
        &["to", "from", "term", "success", "match_index"],
    ),
    ("Event", &["0"]),
    ("EventCase::Timeout", &[]),
    ("EventCase::Restart", &[]),
    ("EventCase::ClientRequest", &["v"]),
    (
        "EventCase::RequestVote",
        &[
            "to",
            "term",
            "candidate_id",
            "last_log_index",
            "last_log_term",
        ],
    ),
    (
        "EventCase::RequestVoteResponse",
        &["to", "from", "term", "vote_granted"],
    ),
    (
        "EventCase::AppendEntries",
        &[
            "to",
            "term",
            "leader_id",
            "prev_log_index",
            "prev_log_term",
            "entries",
            "leader_commit",
        ],
    ),
    (
        "EventCase::AppendEntriesResponse",
        &["to", "from", "term", "success", "match_index"],
    ),
    ("NodeOut", &["node", "out"]),
];

/// Whether `a` and `b` have the same value in the field at the position `field`; false past the last.
pub(crate) fn same_field(a: &Node, b: &Node, field: usize) -> bool {
    match field {
        0 => a.me() == b.me(),
        1 => a.current_term() == b.current_term(),
        2 => a.voted_for() == b.voted_for(),
        3 => a.log() == b.log(),
        4 => a.state() == b.state(),
        5 => a.commit_index() == b.commit_index(),
        6 => a.votes_granted() == b.votes_granted(),
        7 => a.next_index() == b.next_index(),
        8 => a.match_index() == b.match_index(),
        _ => false,
    }
}
