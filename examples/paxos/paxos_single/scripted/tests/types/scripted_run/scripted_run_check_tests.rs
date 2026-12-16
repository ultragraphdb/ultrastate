// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/types/scripted_run/scripted_run_check.rs`, compiled into the library:
//! the checks are internal. This test binary holds the model of `MCSynodClusterBuggy.cfg`
//! (`Buggy = TRUE`), whose `Step` lets a priest vote in a ballot below his `nextBal`, while the
//! committed core does not.
//!
//! Where the buggy `Step` votes and the core does not, `apply` fails with `StepDisagrees`. The
//! buggy `Next` admits every successor the correct `Next` admits, so no step of the committed
//! core fails `check_successor` through `apply`; its test calls it directly.

use std::path::Path;

use paxos_single::{Event, LocalEvent, Message, Set};

use crate::{ScriptError, ScriptedRun};

/// The model with `Buggy = TRUE`, as a path from this crate's folder.
const BUGGY: &str = "../spec/MCSynodClusterBuggy.cfg";

/// A run held to the buggy model.
fn buggy_run() -> ScriptedRun {
    ScriptedRun::with_config(&Path::new(env!("CARGO_MANIFEST_DIR")).join(BUGGY)).unwrap()
}

/// Priest 1 tries ballot 1 and priest 2 receives its NextBallot: priest 2's `nextBal` is 1, and
/// he has not voted.
fn promised_ballot_1(run: &mut ScriptedRun) {
    run.take(1, LocalEvent::try_new_ballot(1).unwrap()).unwrap();
    run.take(1, LocalEvent::send_next_ballot(2).unwrap())
        .unwrap();
    run.deliver(Message::next_ballot(2, 1).unwrap()).unwrap();
    let priest = run.state().nodes()[2];
    assert_eq!((priest.next_bal(), priest.prev_bal()), (1, -1));
}

/// A run in which priest 2 is promised to ballot 1.
fn promised_run() -> ScriptedRun {
    let mut run = buggy_run();
    promised_ballot_1(&mut run);
    run
}

/// Priest 0 conducts ballot 0 with the quorum {1, 2} and decree 1, up to sending BeginBallot to
/// priest 2.
fn begun_ballot_0() -> ScriptedRun {
    let mut run = buggy_run();
    run.take(0, LocalEvent::try_new_ballot(0).unwrap()).unwrap();
    for q in [1, 2] {
        run.take(0, LocalEvent::send_next_ballot(q).unwrap())
            .unwrap();
        run.deliver(Message::next_ballot(q, 0).unwrap()).unwrap();
        run.take(q, LocalEvent::send_last_vote()).unwrap();
        let (vbal, vdec) = (-1, -1);
        let last_vote = Message::last_vote(0, 0, q, vbal, vdec).unwrap();
        run.deliver(last_vote).unwrap();
    }
    let quorum: Set = 0b110;
    run.take(0, LocalEvent::start_polling(quorum, 1).unwrap())
        .unwrap();
    run.take(0, LocalEvent::send_begin_ballot(2).unwrap())
        .unwrap();
    run
}

/// A script that has priest 2, promised to ballot 1, receive BeginBallot for ballot 0 fails at
/// that step: the buggy `Step` votes, the core changes nothing. The state stays.
#[test]
fn a_script_fails_where_the_core_departs_from_step() {
    let mut run = begun_ballot_0();
    promised_ballot_1(&mut run);
    let (before, steps) = (*run.state(), run.steps());
    let message = Message::begin_ballot(2, 0, 1).unwrap();
    let refused = run.deliver(message);
    let Err(ScriptError::StepDisagrees { node, event, .. }) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!((node, event), (2, Event::from(message)));
    assert_eq!((run.state(), run.steps()), (&before, steps));
}

/// Priest 2, promised to ballot 1, receives BeginBallot for ballot 0: the buggy `Step` votes,
/// the core does not, and the check names the node, the event and both results.
#[test]
fn a_step_that_departs_from_step_disagrees() {
    let run = promised_run();
    let priest = run.state().nodes()[2];
    let event = Event::from(Message::begin_ballot(2, 0, 1).unwrap());
    let refused = run.check_step(priest, event);
    let Err(ScriptError::StepDisagrees {
        node,
        event: named,
        generated,
        spec,
    }) = refused
    else {
        panic!("{refused:?}");
    };
    assert_eq!((node, named), (2, event));
    assert!(generated.contains("prevBal |-> -1"), "{generated}");
    assert!(
        spec.contains("prevBal |-> 0") && spec.contains("prevDec |-> 1"),
        "{spec}"
    );
}

/// BeginBallot for the ballot priest 2 promised: the buggy `Step` and the core both vote.
#[test]
fn a_step_both_take_agrees() {
    let run = promised_run();
    let priest = run.state().nodes()[2];
    let event = Event::from(Message::begin_ballot(2, 1, 1).unwrap());
    assert_eq!(run.check_step(priest, event), Ok(()));
}

/// No step of the committed core reaches `NotASuccessor` through `apply`, so the check is called
/// on a script that skips a step: from the initial state, the state after Try New Ballot and Send
/// NextBallot Message is no successor; the state after Try New Ballot alone is one.
#[test]
fn a_state_two_steps_ahead_is_no_successor() {
    let run = buggy_run();
    let mut ahead = buggy_run();
    let tried = LocalEvent::try_new_ballot(0).unwrap();
    ahead.take(0, tried).unwrap();
    assert_eq!(
        run.check_successor(0, Event::from(tried), ahead.state()),
        Ok(())
    );
    let sent = LocalEvent::send_next_ballot(2).unwrap();
    ahead.take(0, sent).unwrap();
    let refused = run.check_successor(0, Event::from(sent), ahead.state());
    let Err(ScriptError::NotASuccessor { node, event, state }) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!((node, event), (0, Event::from(sent)));
    assert!(state.contains("lastTried |-> 0"), "{state}");
    assert!(state.contains(r#"tag |-> "NextBallot""#), "{state}");
}
