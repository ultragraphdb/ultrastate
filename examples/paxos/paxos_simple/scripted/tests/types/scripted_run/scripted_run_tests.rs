// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use paxos_single::{Event, LocalEvent, Message, Status, SynodCluster};
use paxos_single_scripted::{ScriptError, ScriptedRun};

/// A run starts at `init` with no step applied.
#[test]
fn a_run_starts_at_the_initial_state() {
    let run = ScriptedRun::new().unwrap();
    assert_eq!(run.state(), &SynodCluster::init());
    assert_eq!(run.steps(), 0);
}

/// A configuration that does not exist does not load.
#[test]
fn a_missing_configuration_does_not_load() {
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("no_such_model.cfg");
    let refused = ScriptedRun::with_config(&missing);
    assert!(
        matches!(refused, Err(ScriptError::Load(_))),
        "{:?}",
        refused.err()
    );
}

/// A local event is the step of `next`, counted, and a message it sends lands in `net`; the
/// message is then delivered to its addressee.
#[test]
fn a_local_event_and_a_delivered_message_are_steps() {
    let mut run = ScriptedRun::new().unwrap();
    run.take(0, LocalEvent::try_new_ballot(0).unwrap()).unwrap();
    assert_eq!(run.state().nodes()[0].status(), Status::Trying);
    run.take(0, LocalEvent::send_next_ballot(2).unwrap())
        .unwrap();
    let sent = Message::next_ballot(2, 0).unwrap();
    assert!(run.state().net().contains(sent));
    run.deliver(sent).unwrap();
    assert_eq!(run.state().nodes()[2].next_bal(), 0);
    assert_eq!(run.steps(), 3);
}

/// A node that is no priest, or a message not in `net`, is no action; the state stays.
#[test]
fn an_event_that_is_no_action_is_refused() {
    let mut run = ScriptedRun::new().unwrap();
    let forget = LocalEvent::forget();
    assert_eq!(
        run.take(3, forget).err(),
        Some(ScriptError::NotAnAction {
            node: 3,
            event: Event::from(forget),
        })
    );
    let unsent = Message::next_ballot(1, 0).unwrap();
    assert_eq!(
        run.deliver(unsent).err(),
        Some(ScriptError::NotAnAction {
            node: 1,
            event: Event::from(unsent),
        })
    );
    assert_eq!(run.state(), &SynodCluster::init());
    assert_eq!(run.steps(), 0);
}

/// A step that changes nothing, such as trying a ballot the priest does not own, is refused.
#[test]
fn an_event_that_changes_nothing_is_refused() {
    let mut run = ScriptedRun::new().unwrap();
    let foreign = LocalEvent::try_new_ballot(0).unwrap();
    assert_eq!(
        run.take(1, foreign).err(),
        Some(ScriptError::Unchanged {
            node: 1,
            event: Event::from(foreign),
        })
    );
    assert_eq!(run.state(), &SynodCluster::init());
    assert_eq!(run.steps(), 0);
}
