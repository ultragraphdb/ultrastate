// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 ff7a76e0d69eba7ffed5a6f594319d64bf677e7dcaf84fee96c4ef82c57b7fbe

//! The fields of `Node`, by position, and of each type α reads.

use raft_sessions::Node;

/// The name of each field of `Node` in the core and in the specification, in order.
pub(crate) const NODE_FIELDS: [(&str, &str); 4] =
    [("me", "me"), ("at", "at"), ("last", "last"), ("run", "run")];

/// Each struct and variant α reads, with the names of the fields it reads.
pub(crate) const TYPE_FIELDS: [(&str, &[&str]); 14] = [
    ("Node", &["me", "at", "last", "run"]),
    ("LocalEvent", &["0"]),
    ("LocalEventCase::Apply", &["client", "serial"]),
    ("LocalEventCase::Ship", &["to"]),
    ("LocalEventCase::Restart", &[]),
    ("Message", &["0"]),
    ("MessageCase::Snapshot", &["to", "at", "last"]),
    ("Event", &["0"]),
    ("EventCase::Apply", &["client", "serial"]),
    ("EventCase::Ship", &["to"]),
    ("EventCase::Restart", &[]),
    ("EventCase::Snapshot", &["to", "at", "last"]),
    ("NodeOut", &["node", "out"]),
    ("Command", &["client", "serial"]),
];

/// Whether `a` and `b` have the same value in the field at the position `field`; false past the last.
pub(crate) fn same_field(a: Node, b: Node, field: usize) -> bool {
    match field {
        0 => a.me() == b.me(),
        1 => a.at() == b.at(),
        2 => a.last() == b.last(),
        3 => a.run() == b.run(),
        _ => false,
    }
}
