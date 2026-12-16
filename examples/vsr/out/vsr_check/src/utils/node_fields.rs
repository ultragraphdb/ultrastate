// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 12:38:24 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/config/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 8c293623105a800f478bdf52331c85d5ea77345a9cb0ea22b4cc086ae0b412c1

//! The fields of `Node`, by position, and of each type α reads.

use vsr::Node;

/// The name of each field of `Node` in the core and in the specification, in order.
pub(crate) const NODE_FIELDS: [(&str, &str); 17] = [
    ("me", "me"),
    ("nonce", "nonce"),
    ("view", "view"),
    ("status", "status"),
    ("log", "log"),
    ("commit", "commit"),
    ("last_normal", "lastNormal"),
    ("acked", "acked"),
    ("svc_from", "svcFrom"),
    ("dvc_from", "dvcFrom"),
    ("dvc_log", "dvcLog"),
    ("dvc_normal", "dvcNormal"),
    ("dvc_commit", "dvcCommit"),
    ("rec_from", "recFrom"),
    ("rec_view", "recView"),
    ("rec_log", "recLog"),
    ("rec_commit", "recCommit"),
];

/// Each struct and variant α reads, with the names of the fields it reads.
pub(crate) const TYPE_FIELDS: [(&str, &[&str]); 32] = [
    (
        "Node",
        &[
            "me",
            "nonce",
            "view",
            "status",
            "log",
            "commit",
            "last_normal",
            "acked",
            "svc_from",
            "dvc_from",
            "dvc_log",
            "dvc_normal",
            "dvc_commit",
            "rec_from",
            "rec_view",
            "rec_log",
            "rec_commit",
        ],
    ),
    ("LocalEvent", &["0"]),
    ("LocalEventCase::ClientRequest", &["op"]),
    ("LocalEventCase::Timeout", &[]),
    ("LocalEventCase::SendCommit", &[]),
    ("LocalEventCase::SendDoViewChange", &[]),
    ("LocalEventCase::Crash", &[]),
    ("Message", &["0"]),
    ("MessageCase::Prepare", &["to", "v", "op", "n", "k"]),
    ("MessageCase::PrepareOk", &["to", "v", "n", "i"]),
    ("MessageCase::Commit", &["to", "v", "k"]),
    ("MessageCase::StartViewChange", &["to", "v", "i"]),
    (
        "MessageCase::DoViewChange",
        &["to", "v", "l", "vn", "k", "i"],
    ),
    ("MessageCase::StartView", &["to", "v", "l", "k"]),
    ("MessageCase::Recovery", &["to", "i", "x"]),
    (
        "MessageCase::RecoveryResponse",
        &["to", "v", "x", "l", "k", "j"],
    ),
    ("Event", &["0"]),
    ("EventCase::ClientRequest", &["op"]),
    ("EventCase::Timeout", &[]),
    ("EventCase::SendCommit", &[]),
    ("EventCase::SendDoViewChange", &[]),
    ("EventCase::Crash", &[]),
    ("EventCase::Prepare", &["to", "v", "op", "n", "k"]),
    ("EventCase::PrepareOk", &["to", "v", "n", "i"]),
    ("EventCase::Commit", &["to", "v", "k"]),
    ("EventCase::StartViewChange", &["to", "v", "i"]),
    ("EventCase::DoViewChange", &["to", "v", "l", "vn", "k", "i"]),
    ("EventCase::StartView", &["to", "v", "l", "k"]),
    ("EventCase::Recovery", &["to", "i", "x"]),
    (
        "EventCase::RecoveryResponse",
        &["to", "v", "x", "l", "k", "j"],
    ),
    ("NodeOut", &["node", "out"]),
    ("Commitment", &["op", "view"]),
];

/// Whether `a` and `b` have the same value in the field at the position `field`; false past the last.
pub(crate) fn same_field(a: &Node, b: &Node, field: usize) -> bool {
    match field {
        0 => a.me() == b.me(),
        1 => a.nonce() == b.nonce(),
        2 => a.view() == b.view(),
        3 => a.status() == b.status(),
        4 => a.log() == b.log(),
        5 => a.commit() == b.commit(),
        6 => a.last_normal() == b.last_normal(),
        7 => a.acked() == b.acked(),
        8 => a.svc_from() == b.svc_from(),
        9 => a.dvc_from() == b.dvc_from(),
        10 => a.dvc_log() == b.dvc_log(),
        11 => a.dvc_normal() == b.dvc_normal(),
        12 => a.dvc_commit() == b.dvc_commit(),
        13 => a.rec_from() == b.rec_from(),
        14 => a.rec_view() == b.rec_view(),
        15 => a.rec_log() == b.rec_log(),
        16 => a.rec_commit() == b.rec_commit(),
        _ => false,
    }
}
