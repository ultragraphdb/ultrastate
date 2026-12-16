// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 12:21:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 cee2be1dd07481bd170fe0da173c0b58f57487b79c4b98060331dd92224c81f1

//! The fields of `Node`, by position, and of each type α reads.

use paxos_single::Node;

/// The name of each field of `Node` in the core and in the specification, in order.
pub(crate) const NODE_FIELDS: [(&str, &str); 11] = [
    ("me", "me"),
    ("outcome", "outcome"),
    ("last_tried", "lastTried"),
    ("prev_bal", "prevBal"),
    ("prev_dec", "prevDec"),
    ("next_bal", "nextBal"),
    ("status", "status"),
    ("prev_votes", "prevVotes"),
    ("quorum", "quorum"),
    ("voters", "voters"),
    ("decree", "decree"),
];

/// Each struct and variant α reads, with the names of the fields it reads.
pub(crate) const TYPE_FIELDS: [(&str, &[&str]); 34] = [
    ("VoteSlot", &["got", "bal", "dec"]),
    (
        "Node",
        &[
            "me",
            "outcome",
            "last_tried",
            "prev_bal",
            "prev_dec",
            "next_bal",
            "status",
            "prev_votes",
            "quorum",
            "voters",
            "decree",
        ],
    ),
    ("LocalEvent", &["0"]),
    ("LocalEventCase::TryNewBallot", &["b"]),
    ("LocalEventCase::SendNextBallot", &["to"]),
    ("LocalEventCase::SendBeginBallot", &["to"]),
    ("LocalEventCase::SendSuccess", &["to"]),
    ("LocalEventCase::StartPolling", &["q", "d"]),
    ("LocalEventCase::SendLastVote", &[]),
    ("LocalEventCase::SendVoted", &[]),
    ("LocalEventCase::Succeed", &[]),
    ("LocalEventCase::Forget", &[]),
    ("Message", &["0"]),
    ("MessageCase::NextBallot", &["to", "b"]),
    ("MessageCase::LastVote", &["to", "b", "pst", "vbal", "vdec"]),
    ("MessageCase::BeginBallot", &["to", "b", "d"]),
    ("MessageCase::Voted", &["to", "b", "pst"]),
    ("MessageCase::Success", &["to", "d"]),
    ("Event", &["0"]),
    ("EventCase::TryNewBallot", &["b"]),
    ("EventCase::SendNextBallot", &["to"]),
    ("EventCase::SendBeginBallot", &["to"]),
    ("EventCase::SendSuccess", &["to"]),
    ("EventCase::StartPolling", &["q", "d"]),
    ("EventCase::SendLastVote", &[]),
    ("EventCase::SendVoted", &[]),
    ("EventCase::Succeed", &[]),
    ("EventCase::Forget", &[]),
    ("EventCase::NextBallot", &["to", "b"]),
    ("EventCase::LastVote", &["to", "b", "pst", "vbal", "vdec"]),
    ("EventCase::BeginBallot", &["to", "b", "d"]),
    ("EventCase::Voted", &["to", "b", "pst"]),
    ("EventCase::Success", &["to", "d"]),
    ("NodeOut", &["node", "out"]),
];

/// Whether `a` and `b` have the same value in the field at the position `field`; false past the last.
pub(crate) fn same_field(a: &Node, b: &Node, field: usize) -> bool {
    match field {
        0 => a.me() == b.me(),
        1 => a.outcome() == b.outcome(),
        2 => a.last_tried() == b.last_tried(),
        3 => a.prev_bal() == b.prev_bal(),
        4 => a.prev_dec() == b.prev_dec(),
        5 => a.next_bal() == b.next_bal(),
        6 => a.status() == b.status(),
        7 => a.prev_votes() == b.prev_votes(),
        8 => a.quorum() == b.quorum(),
        9 => a.voters() == b.voters(),
        10 => a.decree() == b.decree(),
        _ => false,
    }
}
