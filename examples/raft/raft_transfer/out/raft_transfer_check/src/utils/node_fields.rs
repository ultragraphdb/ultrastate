// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 ad4710be00327cc9b70c1af6b3913d3411e8e123c8de8929373165c808ada4cb

//! The fields of `Node`, by position, and of each type α reads.

use raft_transfer::Node;

/// The name of each field of `Node` in the core and in the specification, in order.
pub(crate) const NODE_FIELDS: [(&str, &str); 5] = [
    ("me", "me"),
    ("term", "term"),
    ("leads", "leads"),
    ("target", "target"),
    ("stand", "stand"),
];

/// Each struct and variant α reads, with the names of the fields it reads.
pub(crate) const TYPE_FIELDS: [(&str, &[&str]); 17] = [
    ("Node", &["me", "term", "leads", "target", "stand"]),
    ("LocalEvent", &["0"]),
    ("LocalEventCase::Raft", &["term", "leads"]),
    ("LocalEventCase::Transfer", &["server"]),
    ("LocalEventCase::Holds", &["server"]),
    ("LocalEventCase::Abort", &[]),
    ("LocalEventCase::Restart", &[]),
    ("Message", &["0"]),
    ("MessageCase::TimeoutNow", &["to", "term"]),
    ("Event", &["0"]),
    ("EventCase::Raft", &["term", "leads"]),
    ("EventCase::Transfer", &["server"]),
    ("EventCase::Holds", &["server"]),
    ("EventCase::Abort", &[]),
    ("EventCase::Restart", &[]),
    ("EventCase::TimeoutNow", &["to", "term"]),
    ("NodeOut", &["node", "out"]),
];

/// Whether `a` and `b` have the same value in the field at the position `field`; false past the last.
pub(crate) fn same_field(a: Node, b: Node, field: usize) -> bool {
    match field {
        0 => a.me() == b.me(),
        1 => a.term() == b.term(),
        2 => a.leads() == b.leads(),
        3 => a.target() == b.target(),
        4 => a.stand() == b.stand(),
        _ => false,
    }
}
