// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 12:38:22 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 83dc49fa234910aee6a7fc165d0ee75ff626d0eadafa62a73dc668bad6b89eed

//! The fields of `Node`, by position, and of each type α reads.

use paxos_multi::Node;

/// The name of each field of `Node` in the core and in the specification, in order.
pub(crate) const NODE_FIELDS: [(&str, &str); 12] = [
    ("me", "me"),
    ("outcome", "outcome"),
    ("last_tried", "lastTried"),
    ("next_bal", "nextBal"),
    ("prev_bal", "prevBal"),
    ("prev_dec", "prevDec"),
    ("status", "status"),
    ("senders", "senders"),
    ("max_vote", "maxVote"),
    ("quorum", "quorum"),
    ("decree", "decree"),
    ("voters", "voters"),
];

/// Each struct and variant α reads, with the names of the fields it reads.
pub(crate) const TYPE_FIELDS: [(&str, &[&str]); 22] = [
    ("Vote", &["bal", "dec"]),
    (
        "Node",
        &[
            "me",
            "outcome",
            "last_tried",
            "next_bal",
            "prev_bal",
            "prev_dec",
            "status",
            "senders",
            "max_vote",
            "quorum",
            "decree",
            "voters",
        ],
    ),
    ("LocalEvent", &["0"]),
    ("LocalEventCase::TryNewBallot", &["b"]),
    ("LocalEventCase::Propose", &["num", "d"]),
    ("LocalEventCase::Forget", &[]),
    ("Message", &["0"]),
    ("MessageCase::NextBallot", &["to", "b", "n"]),
    (
        "MessageCase::LastVote",
        &["to", "b", "pst", "vote", "known"],
    ),
    ("MessageCase::BeginBallot", &["to", "b", "q", "num", "d"]),
    ("MessageCase::Voted", &["to", "b", "num", "pst"]),
    ("MessageCase::Success", &["to", "num", "d"]),
    ("Event", &["0"]),
    ("EventCase::TryNewBallot", &["b"]),
    ("EventCase::Propose", &["num", "d"]),
    ("EventCase::Forget", &[]),
    ("EventCase::NextBallot", &["to", "b", "n"]),
    ("EventCase::LastVote", &["to", "b", "pst", "vote", "known"]),
    ("EventCase::BeginBallot", &["to", "b", "q", "num", "d"]),
    ("EventCase::Voted", &["to", "b", "num", "pst"]),
    ("EventCase::Success", &["to", "num", "d"]),
    ("NodeOut", &["node", "out"]),
];

/// Whether `a` and `b` have the same value in the field at the position `field`; false past the last.
pub(crate) fn same_field(a: &Node, b: &Node, field: usize) -> bool {
    match field {
        0 => a.me() == b.me(),
        1 => a.outcome() == b.outcome(),
        2 => a.last_tried() == b.last_tried(),
        3 => a.next_bal() == b.next_bal(),
        4 => a.prev_bal() == b.prev_bal(),
        5 => a.prev_dec() == b.prev_dec(),
        6 => a.status() == b.status(),
        7 => a.senders() == b.senders(),
        8 => a.max_vote() == b.max_vote(),
        9 => a.quorum() == b.quorum(),
        10 => a.decree() == b.decree(),
        11 => a.voters() == b.voters(),
        _ => false,
    }
}
