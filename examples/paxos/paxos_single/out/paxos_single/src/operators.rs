// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 d9ebb2e99681310b90224dd52e242b2fa270218388e0ce2c652c60d676e903d6

//! The operators of SynodPriest.tla that `step` and `init_node` call.

use crate::{
    at, bit, card, narrow, witness, Message, Node, NodeOut, Set, Status, VoteSlot, BALLOT, N,
    NO_BALLOT, NO_DECREE, PRIEST,
};

/// From `Owner` (SynodPriest.tla:69).
pub(crate) fn owner(b: i32) -> i32 {
    b.rem_euclid(N)
}

/// From `NoVote` (SynodPriest.tla:35).
pub(crate) fn no_vote() -> VoteSlot {
    VoteSlot {
        got: false,
        bal: narrow(NO_BALLOT),
        dec: narrow(NO_DECREE),
    }
}

/// From `Blank` (SynodPriest.tla:100).
pub(crate) fn blank(s: Node) -> Node {
    let mut r = s;
    r.status = Status::Idle;
    r.prev_votes = PRIEST.map(|_| no_vote());
    r.quorum = 0;
    r.voters = 0;
    r.decree = narrow(NO_DECREE);
    r
}

/// From `Quiet` (SynodPriest.tla:96).
pub(crate) fn quiet(s: Node) -> NodeOut {
    NodeOut { node: s, out: None }
}

/// From `Send` (SynodPriest.tla:97).
pub(crate) fn send(s: Node, m: Message) -> NodeOut {
    NodeOut {
        node: s,
        out: Some(m),
    }
}

/// From `IsMajority` (SynodPriest.tla:71).
pub(crate) fn is_majority(q: Set) -> bool {
    (2 * card(q)) > N
}

/// From `Senders` (SynodPriest.tla:74).
pub(crate) fn senders(s: Node) -> Set {
    PRIEST
        .iter()
        .copied()
        .filter(|&p| at(&s.prev_votes, p).got)
        .fold(0, |acc, x| acc | bit(x))
}

/// From `HasBal` (SynodPriest.tla:77).
pub(crate) fn has_bal(s: Node, p: i32) -> bool {
    at(&s.prev_votes, p).got && (i32::from(at(&s.prev_votes, p).bal) != NO_BALLOT)
}

/// From `MaxVoteBal` (SynodPriest.tla:80).
pub(crate) fn max_vote_bal(s: Node) -> i32 {
    if PRIEST.iter().copied().any(|p| has_bal(s, p)) {
        witness(BALLOT.iter().copied().find(|&x| {
            PRIEST
                .iter()
                .copied()
                .any(|p| has_bal(s, p) && (i32::from(at(&s.prev_votes, p).bal) == x))
                && PRIEST
                    .iter()
                    .copied()
                    .all(|p| !has_bal(s, p) || (i32::from(at(&s.prev_votes, p).bal) <= x))
        }))
    } else {
        NO_BALLOT
    }
}

/// From `MaxVoteDec` (SynodPriest.tla:89).
pub(crate) fn max_vote_dec(s: Node) -> i32 {
    let mb = max_vote_bal(s);
    if mb == NO_BALLOT {
        NO_DECREE
    } else {
        i32::from(
            at(
                &s.prev_votes,
                witness(
                    PRIEST
                        .iter()
                        .copied()
                        .find(|&p| has_bal(s, p) && (i32::from(at(&s.prev_votes, p).bal) == mb)),
                ),
            )
            .dec,
        )
    }
}

/// From `InitNode` (SynodPriest.tla:62).
#[must_use]
pub fn init_node(p: i32) -> Node {
    Node {
        me: narrow(p),
        outcome: narrow(NO_DECREE),
        last_tried: narrow(NO_BALLOT),
        prev_bal: narrow(NO_BALLOT),
        prev_dec: narrow(NO_DECREE),
        next_bal: narrow(NO_BALLOT),
        status: Status::Idle,
        prev_votes: PRIEST.map(|_| no_vote()),
        quorum: 0,
        voters: 0,
        decree: narrow(NO_DECREE),
    }
}
