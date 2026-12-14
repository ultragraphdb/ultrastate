// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One Synod ballot end to end, the six steps of the basic protocol (*The Part-Time Parliament*,
//! §2.3) taken through the actions of appendix A1. Priest 0 conducts ballot 0 with the quorum
//! {1, 2}; no vote was cast before, so he may choose any decree, and chooses 1. The decree ends
//! in every priest's ledger.
//!
//! A step of the paper is several actions of A1: a priest sends a message in one action, and its
//! addressee receives it in another.

use paxos_single::{LocalEvent, Message, Node, Set, Status, NO_BALLOT, NO_DECREE};
use paxos_single_scripted::ScriptedRun;

/// The priest who conducts the ballot, its owner: `0 % 3`.
const P: i32 = 0;
/// The ballot number.
const B: i8 = 0;
/// The decree.
const D: i8 = 1;
/// The quorum {1, 2}, as a bitset.
const Q: Set = 0b110;
/// −∞ and BLANK in a message: no ballot, no decree.
const NONE: i8 = -1;

/// The ballot from Try New Ballot to Success, every priest's ledger holding the decree.
#[test]
fn one_ballot_end_to_end() {
    let mut run = ScriptedRun::new().unwrap();
    step_1_next_ballot(&mut run);
    step_2_last_vote(&mut run);
    step_3_begin_ballot(&mut run);
    step_4_voted(&mut run);
    step_5_success(&mut run);
    step_6_ledger(&mut run);
    assert!(run
        .state()
        .nodes()
        .iter()
        .all(|n| n.outcome() == i32::from(D)));
    assert!(run.state().consistent());
    assert_eq!(run.state().net().len(), 10, "two of each message");
    assert_eq!(run.steps(), 23);
}

/// (1) "Priest p chooses a new ballot number b greater than lastTried[p], sets lastTried[p] to
/// b, and sends a NextBallot(b) message to some set of priests": Try New Ballot, then Send
/// NextBallot Message to priests 1 and 2.
fn step_1_next_ballot(run: &mut ScriptedRun) {
    run.take(P, LocalEvent::TryNewBallot { b: B }).unwrap();
    let p = node(run, 0);
    assert_eq!(p.last_tried(), i32::from(B));
    assert_eq!(p.status(), Status::Trying);
    assert!(run.state().net().is_empty());
    for q in [1, 2] {
        run.take(P, LocalEvent::SendNextBallot { to: q }).unwrap();
        assert!(run
            .state()
            .net()
            .contains(Message::NextBallot { to: q, b: B }));
    }
    assert_eq!(run.state().net().len(), 2);
}

/// (2) "Upon receipt of a NextBallot(b) message from p with b > nextBal[q], priest q sets
/// nextBal[q] to b and sends a LastVote(b, v) message to p, where v equals prevVote[q]":
/// Receive NextBallot, then Send LastVote Message, by priests 1 and 2. Neither has voted: v is
/// −∞ with BLANK.
fn step_2_last_vote(run: &mut ScriptedRun) {
    for q in [1, 2] {
        run.deliver(Message::NextBallot { to: q, b: B }).unwrap();
        assert_eq!(node(run, q).next_bal(), i32::from(B));
        run.take(i32::from(q), LocalEvent::SendLastVote).unwrap();
        let last_vote = Message::LastVote {
            to: 0,
            b: B,
            pst: q,
            vbal: NONE,
            vdec: NONE,
        };
        assert!(run.state().net().contains(last_vote));
    }
    assert_eq!(run.state().net().len(), 4);
}

/// (3) "After receiving a LastVote(b, v) message from every priest in some majority set Q,
/// where b = lastTried[p], priest p initiates a new ballot with number b, quorum Q, and decree
/// d, where d is chosen to satisfy B3. He then sends a BeginBallot(b, d) message to every priest
/// in Q": Receive LastVote from 1 and 2, Start Polling Majority Set Q, Send BeginBallot Message.
/// No reported vote has a ballot, so B3 leaves d free.
fn step_3_begin_ballot(run: &mut ScriptedRun) {
    for q in [1, 2] {
        let last_vote = Message::LastVote {
            to: 0,
            b: B,
            pst: q,
            vbal: NONE,
            vdec: NONE,
        };
        run.deliver(last_vote).unwrap();
        let v = node(run, 0).prev_votes()[at(q)];
        assert!(v.got());
        assert_eq!((v.bal(), v.dec()), (NO_BALLOT, NO_DECREE));
    }
    run.take(P, LocalEvent::StartPolling { q: Q, d: D })
        .unwrap();
    let p = node(run, 0);
    assert_eq!(p.status(), Status::Polling);
    assert_eq!(p.quorum(), Q);
    assert_eq!(p.voters(), 0);
    assert_eq!(p.decree(), i32::from(D));
    for q in [1, 2] {
        run.take(P, LocalEvent::SendBeginBallot { to: q }).unwrap();
        assert!(run
            .state()
            .net()
            .contains(Message::BeginBallot { to: q, b: B, d: D }));
    }
    assert_eq!(run.state().net().len(), 6);
}

/// (4) "Upon receipt of a BeginBallot(b, d) message with b = nextBal[q], priest q casts his
/// vote in ballot number b, sets prevVote[q] to this vote, and sends a Voted(b, q) message to
/// p": Receive BeginBallot, then Send Voted Message, by priests 1 and 2. The vote enters the
/// history 𝓑, the cluster's `votes`.
fn step_4_voted(run: &mut ScriptedRun) {
    for q in [1, 2] {
        run.deliver(Message::BeginBallot { to: q, b: B, d: D })
            .unwrap();
        assert_eq!(node(run, q).prev_bal(), i32::from(B));
        assert_eq!(node(run, q).prev_dec(), i32::from(D));
        assert!(run.state().votes()[at(q)].contains((i32::from(B), i32::from(D))));
        assert_eq!(run.state().votes()[at(q)].len(), 1);
        run.take(i32::from(q), LocalEvent::SendVoted).unwrap();
        assert!(run.state().net().contains(Message::Voted {
            to: 0,
            b: B,
            pst: q
        }));
    }
    assert!(run.state().votes()[0].is_empty());
    assert_eq!(run.state().net().len(), 8);
}

/// (5) "If p has received a Voted(b, q) message from every priest q in Q (the quorum for ballot
/// number b), where b = lastTried[p], then he writes d (the decree of that ballot) in his
/// ledger and sends a Success(d) message to every priest": Receive Voted from 1 and 2, Succeed,
/// and Send Success Message to the others.
fn step_5_success(run: &mut ScriptedRun) {
    let mut voters: Set = 0;
    for q in [1, 2] {
        run.deliver(Message::Voted {
            to: 0,
            b: B,
            pst: q,
        })
        .unwrap();
        voters |= 1 << q;
        assert_eq!(node(run, 0).voters(), voters);
        assert_eq!(node(run, 0).outcome(), NO_DECREE);
    }
    run.take(P, LocalEvent::Succeed).unwrap();
    assert_eq!(node(run, 0).outcome(), i32::from(D));
    for q in [1, 2] {
        run.take(P, LocalEvent::SendSuccess { to: q }).unwrap();
        assert!(run.state().net().contains(Message::Success { to: q, d: D }));
    }
    assert_eq!(run.state().net().len(), 10);
}

/// (6) "Upon receiving a Success(d) message, a priest enters decree d in his ledger": Receive
/// Success, by priests 1 and 2.
fn step_6_ledger(run: &mut ScriptedRun) {
    for q in [1, 2] {
        assert_eq!(node(run, q).outcome(), NO_DECREE);
        run.deliver(Message::Success { to: q, d: D }).unwrap();
        assert_eq!(node(run, q).outcome(), i32::from(D));
    }
}

/// Priest `q`'s state.
fn node(run: &ScriptedRun, q: i8) -> Node {
    run.state().nodes()[at(q)]
}

/// The position of priest `q` in the cluster's arrays.
fn at(q: i8) -> usize {
    usize::try_from(q).unwrap()
}
