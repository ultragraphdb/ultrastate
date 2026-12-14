// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A second ballot keeping the decree (*The Part-Time Parliament*, §2.1 and §2.3). Priest 0
//! conducts ballot 0 with the quorum {1, 2} and decree 1; only priest 2 receives the
//! BeginBallot message and votes, and no Voted message is sent, so ballot 0 never succeeds.
//! Priest 1 then conducts ballot 1 with the quorum {0, 2}. Priest 2's LastVote reports his vote
//! in ballot 0, so B3 requires ballot 1's decree to be 1: Start Polling offers decree 0, and
//! priest 1 must choose 1. Ballot 1 succeeds with decree 1, which ends in every priest's
//! ledger.

use paxos_single::{LocalEvent, Message, Node, Set, Status};
use paxos_single_scripted::ScriptedRun;

/// The decree priest 2 voted for in ballot 0.
const D: i8 = 1;
/// The decree Start Polling offers in ballot 1, which B3 overrides.
const OFFERED: i8 = 0;
/// −∞ and BLANK in a message: no ballot, no decree.
const NONE: i8 = -1;

/// Ballot 1 learns priest 2's vote of ballot 0 and succeeds with its decree.
#[test]
fn a_second_ballot_keeps_the_decree() {
    let mut run = ScriptedRun::new().unwrap();
    first_ballot_one_vote(&mut run);
    second_ballot_learns_the_vote(&mut run);
    second_ballot_chooses_the_decree(&mut run);
    second_ballot_succeeds(&mut run);
    assert!(run
        .state()
        .nodes()
        .iter()
        .all(|n| n.outcome() == i32::from(D)));
    assert!(run.state().consistent());
    assert_eq!(run.steps(), 35);
}

/// Ballot 0, steps (1)–(4) of §2.3 up to priest 2's vote: priest 0 sends NextBallot(0) to 1
/// and 2, both answer LastVote(0, −∞), priest 0 starts polling {1, 2} with decree 1 and sends
/// BeginBallot(0, 1) to priest 2 only, who votes.
fn first_ballot_one_vote(run: &mut ScriptedRun) {
    run.take(0, LocalEvent::TryNewBallot { b: 0 }).unwrap();
    for q in [1, 2] {
        run.take(0, LocalEvent::SendNextBallot { to: q }).unwrap();
        run.deliver(Message::NextBallot { to: q, b: 0 }).unwrap();
        run.take(i32::from(q), LocalEvent::SendLastVote).unwrap();
        let last_vote = Message::LastVote {
            to: 0,
            b: 0,
            pst: q,
            vbal: NONE,
            vdec: NONE,
        };
        run.deliver(last_vote).unwrap();
    }
    let start = LocalEvent::StartPolling { q: 0b110, d: D };
    run.take(0, start).unwrap();
    assert_eq!(node(run, 0).decree(), i32::from(D));
    run.take(0, LocalEvent::SendBeginBallot { to: 2 }).unwrap();
    run.deliver(Message::BeginBallot { to: 2, b: 0, d: D })
        .unwrap();
    assert_eq!(
        (node(run, 2).prev_bal(), node(run, 2).prev_dec()),
        (0, i32::from(D))
    );
    assert!(run.state().votes()[2].contains((0, i32::from(D))));
    assert!(run.state().votes()[1].is_empty(), "priest 1 has not voted");
    assert!(
        run.state().nodes().iter().all(|n| n.outcome() == -1),
        "no ledger holds a decree"
    );
}

/// Ballot 1, steps (1) and (2): priest 1, its owner (`1 % 3`), sends NextBallot(1) to 0 and 2.
/// Priest 0 has not voted and reports −∞; priest 2 reports his vote in ballot 0 for decree 1.
/// Priest 1 receives both LastVote messages.
fn second_ballot_learns_the_vote(run: &mut ScriptedRun) {
    run.take(1, LocalEvent::TryNewBallot { b: 1 }).unwrap();
    assert_eq!(node(run, 1).last_tried(), 1);
    assert_eq!(node(run, 1).status(), Status::Trying);
    for (q, vbal, vdec) in [(0, NONE, NONE), (2, 0, D)] {
        run.take(1, LocalEvent::SendNextBallot { to: q }).unwrap();
        run.deliver(Message::NextBallot { to: q, b: 1 }).unwrap();
        assert_eq!(node(run, q).next_bal(), 1);
        run.take(i32::from(q), LocalEvent::SendLastVote).unwrap();
        let last_vote = Message::LastVote {
            to: 1,
            b: 1,
            pst: q,
            vbal,
            vdec,
        };
        assert!(run.state().net().contains(last_vote));
        run.deliver(last_vote).unwrap();
        let v = node(run, 1).prev_votes()[at(q)];
        assert!(v.got());
        assert_eq!((v.bal(), v.dec()), (i32::from(vbal), i32::from(vdec)));
    }
}

/// Ballot 1, step (3): "priest p initiates a new ballot with number b, quorum Q, and decree d,
/// where d is chosen to satisfy B3". The greatest vote reported, priest 2's in ballot 0, has
/// decree 1, so priest 1 polls {0, 2} with decree 1 although Start Polling offers decree 0.
fn second_ballot_chooses_the_decree(run: &mut ScriptedRun) {
    let quorum: Set = 0b101;
    let start = LocalEvent::StartPolling {
        q: quorum,
        d: OFFERED,
    };
    run.take(1, start).unwrap();
    let p = node(run, 1);
    assert_eq!(p.status(), Status::Polling);
    assert_eq!(p.quorum(), quorum);
    assert_eq!(
        p.decree(),
        i32::from(D),
        "B3: the decree of the greatest vote"
    );
    for q in [0, 2] {
        run.take(1, LocalEvent::SendBeginBallot { to: q }).unwrap();
        assert!(run
            .state()
            .net()
            .contains(Message::BeginBallot { to: q, b: 1, d: D }));
    }
}

/// Ballot 1, steps (4)–(6): priests 0 and 2 vote in ballot 1 for decree 1, priest 1 receives
/// both Voted messages, succeeds, and sends Success(1) to 0 and 2, who enter it in their ledgers.
fn second_ballot_succeeds(run: &mut ScriptedRun) {
    for q in [0, 2] {
        run.deliver(Message::BeginBallot { to: q, b: 1, d: D })
            .unwrap();
        assert_eq!(node(run, q).prev_bal(), 1);
        assert!(run.state().votes()[at(q)].contains((1, i32::from(D))));
        run.take(i32::from(q), LocalEvent::SendVoted).unwrap();
        run.deliver(Message::Voted {
            to: 1,
            b: 1,
            pst: q,
        })
        .unwrap();
    }
    assert_eq!(
        run.state().votes()[2].len(),
        2,
        "priest 2 voted in ballots 0 and 1"
    );
    run.take(1, LocalEvent::Succeed).unwrap();
    assert_eq!(node(run, 1).outcome(), i32::from(D));
    for q in [0, 2] {
        run.take(1, LocalEvent::SendSuccess { to: q }).unwrap();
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
