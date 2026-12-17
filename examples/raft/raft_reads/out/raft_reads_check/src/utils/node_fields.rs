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
// Content:    sha256 fbf110a4a146bfa0e547d5097a0ad7bbfbe88f5843a79474d2fad5d9466c0e8a

//! The fields of `Node`, by position, and of each type α reads.

use raft_reads::Node;

/// The name of each field of `Node` in the core and in the specification, in order.
pub(crate) const NODE_FIELDS: [(&str, &str); 7] = [
    ("me", "me"),
    ("term", "term"),
    ("ready", "ready"),
    ("sent", "sent"),
    ("done", "done"),
    ("index", "index"),
    ("answers", "answers"),
];

/// Each struct and variant α reads, with the names of the fields it reads.
pub(crate) const TYPE_FIELDS: [(&str, &[&str]); 15] = [
    (
        "Node",
        &["me", "term", "ready", "sent", "done", "index", "answers"],
    ),
    ("LocalEvent", &["0"]),
    ("LocalEventCase::Raft", &["term", "ready"]),
    ("LocalEventCase::Ask", &[]),
    ("LocalEventCase::Restart", &[]),
    ("Message", &["0"]),
    ("MessageCase::Check", &["to", "from", "term", "read"]),
    ("MessageCase::Answer", &["to", "from", "term", "read"]),
    ("Event", &["0"]),
    ("EventCase::Raft", &["term", "ready"]),
    ("EventCase::Ask", &[]),
    ("EventCase::Restart", &[]),
    ("EventCase::Check", &["to", "from", "term", "read"]),
    ("EventCase::Answer", &["to", "from", "term", "read"]),
    ("NodeOut", &["node", "out"]),
];

/// Whether `a` and `b` have the same value in the field at the position `field`; false past the last.
pub(crate) fn same_field(a: Node, b: Node, field: usize) -> bool {
    match field {
        0 => a.me() == b.me(),
        1 => a.term() == b.term(),
        2 => a.ready() == b.ready(),
        3 => a.sent() == b.sent(),
        4 => a.done() == b.done(),
        5 => a.index() == b.index(),
        6 => a.answers() == b.answers(),
        _ => false,
    }
}
