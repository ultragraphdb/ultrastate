// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 74881dff1db6a7835d5c3e38c7bae91f4a19d637cffdc19ac7e6b03b3162d67b

//! The operators of ParliamentLegislator.tla that `step` and `init_node` call.

use crate::{
    at, card, narrow, witness, Message, MessageSeq3, Node, NodeOut, Set, Status, Vote, MAX_NUMBER,
    N, NO_BALLOT, NO_DECREE, NUMBER,
};

/// From `Owner` (ParliamentLegislator.tla:90).
pub(crate) fn owner(b: i32) -> i32 {
    b.rem_euclid(N)
}

/// From `NoVote` (ParliamentLegislator.tla:48).
pub(crate) fn no_vote() -> Vote {
    Vote {
        bal: narrow(NO_BALLOT),
        dec: narrow(NO_DECREE),
    }
}

/// From `Blank` (ParliamentLegislator.tla:120).
pub(crate) fn blank(s: Node) -> Node {
    let mut r = s;
    r.status = Status::Idle;
    r.senders = 0;
    r.max_vote = NUMBER.map(|_| no_vote());
    r.quorum = 0;
    r.decree = NUMBER.map(|_| narrow(NO_DECREE));
    r.voters = NUMBER.map(|_| 0);
    r
}

/// From `Prefix` (ParliamentLegislator.tla:96).
pub(crate) fn prefix(s: Node) -> i32 {
    if NUMBER
        .iter()
        .copied()
        .all(|k| i32::from(at(&s.outcome, k)) != NO_DECREE)
    {
        MAX_NUMBER
    } else {
        witness(NUMBER.iter().copied().find(|&k| {
            (i32::from(at(&s.outcome, k)) == NO_DECREE)
                && (0..=(k - 1)).all(|j| i32::from(at(&s.outcome, j)) != NO_DECREE)
        })) - 1
    }
}

/// From `Quiet` (ParliamentLegislator.tla:116).
pub(crate) fn quiet(s: Node) -> NodeOut {
    NodeOut {
        node: s,
        out: MessageSeq3::EMPTY,
    }
}

/// From `Reported` (ParliamentLegislator.tla:111).
pub(crate) fn reported(s: Node, n: i32, k: i32) -> Vote {
    if (k <= n) || (i32::from(at(&s.outcome, k)) != NO_DECREE) {
        no_vote()
    } else {
        Vote {
            bal: narrow(i32::from(at(&s.prev_bal, k))),
            dec: narrow(i32::from(at(&s.prev_dec, k))),
        }
    }
}

/// From `Known` (ParliamentLegislator.tla:114).
pub(crate) fn known(s: Node, n: i32, k: i32) -> i32 {
    if k <= n {
        NO_DECREE
    } else {
        i32::from(at(&s.outcome, k))
    }
}

/// From `Send` (ParliamentLegislator.tla:117).
pub(crate) fn send(s: Node, m: Message) -> NodeOut {
    NodeOut {
        node: s,
        out: MessageSeq3::EMPTY.push(m),
    }
}

/// From `IsMajority` (ParliamentLegislator.tla:92).
pub(crate) fn is_majority(q: Set) -> bool {
    (2 * card(q)) > N
}

/// From `Taken` (ParliamentLegislator.tla:103).
pub(crate) fn taken(s: Node, k: i32) -> bool {
    (i32::from(at(&s.max_vote, k).dec) != NO_DECREE)
        || (i32::from(at(&s.outcome, k)) != NO_DECREE)
        || (i32::from(at(&s.decree, k)) != NO_DECREE)
}

/// From `InitNode` (ParliamentLegislator.tla:81).
#[must_use]
pub fn init_node(p: i32) -> Node {
    Node {
        me: narrow(p),
        outcome: NUMBER.map(|_| narrow(NO_DECREE)),
        last_tried: narrow(NO_BALLOT),
        next_bal: narrow(NO_BALLOT),
        prev_bal: NUMBER.map(|_| narrow(NO_BALLOT)),
        prev_dec: NUMBER.map(|_| narrow(NO_DECREE)),
        status: Status::Idle,
        senders: 0,
        max_vote: NUMBER.map(|_| no_vote()),
        quorum: 0,
        decree: NUMBER.map(|_| narrow(NO_DECREE)),
        voters: NUMBER.map(|_| 0),
    }
}
