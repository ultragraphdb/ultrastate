// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:11:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 31a092e188fa2f351509524ad989e2c9e435e2add985811234e714cc4bf6f1db

//! The fields of `Node`, by position, and of each type α reads.

use election::Node;

/// The name of each field of `Node` in the core and in the specification, in order.
pub(crate) const NODE_FIELDS: [(&str, &str); 4] = [
    ("me", "me"),
    ("vote", "vote"),
    ("backers", "backers"),
    ("leader", "leader"),
];

/// Each struct and variant α reads, with the names of the fields it reads.
pub(crate) const TYPE_FIELDS: [(&str, &[&str]); 15] = [
    ("Node", &["me", "vote", "backers", "leader"]),
    ("LocalEvent", &["0"]),
    ("LocalEventCase::Campaign", &["to"]),
    ("LocalEventCase::Win", &[]),
    ("LocalEventCase::Crash", &[]),
    ("Message", &["0"]),
    ("MessageCase::Ask", &["to", "from"]),
    ("MessageCase::Grant", &["to", "from"]),
    ("Event", &["0"]),
    ("EventCase::Campaign", &["to"]),
    ("EventCase::Win", &[]),
    ("EventCase::Crash", &[]),
    ("EventCase::Ask", &["to", "from"]),
    ("EventCase::Grant", &["to", "from"]),
    ("NodeOut", &["node", "out"]),
];

/// Whether `a` and `b` have the same value in the field at the position `field`; false past the last.
pub(crate) fn same_field(a: Node, b: Node, field: usize) -> bool {
    match field {
        0 => a.me() == b.me(),
        1 => a.vote() == b.vote(),
        2 => a.backers() == b.backers(),
        3 => a.leader() == b.leader(),
        _ => false,
    }
}
