// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An ordered reliable link around an actor with timers, random choices
//! and storage: each passes through the link, and the link's storage
//! survives a restart.

use std::borrow::Cow;
use std::time::Duration;
use ultrastate_sweep::{model_timeout, Actor, Command, Id, OrlActor, OrlMsg, OrlTimer, Out};

/// An actor that sets a timer and offers a choice on start, and on each
/// event saves its count and sends it to actor 1.
#[derive(Clone)]
struct Saver;

impl Actor for Saver {
    type Msg = u8;
    type State = u8;
    type Timer = char;
    type Random = char;
    type Storage = u8;

    fn on_start(&self, _id: Id, storage: &Option<u8>, o: &mut Out<Self>) -> u8 {
        o.set_timer('t', model_timeout());
        o.cancel_timer('x');
        o.choose_random("k", vec!['r']);
        storage.unwrap_or(0)
    }

    fn on_msg(&self, _id: Id, state: &mut Cow<'_, u8>, _src: Id, msg: u8, o: &mut Out<Self>) {
        if msg > 0 {
            *state.to_mut() += msg;
            o.save(**state);
        }
    }

    fn on_timeout(&self, _id: Id, state: &mut Cow<'_, u8>, timer: &char, o: &mut Out<Self>) {
        if *timer == 't' {
            *state.to_mut() += 1;
            o.send(Id::from(1_usize), **state);
        }
    }

    fn on_random(&self, _id: Id, state: &mut Cow<'_, u8>, random: &char, o: &mut Out<Self>) {
        if *random == 'r' {
            *state.to_mut() += 10;
            o.save(**state);
        }
    }

    fn name(&self) -> String {
        "saver".to_owned()
    }
}

fn link() -> OrlActor<Saver> {
    OrlActor::new(Duration::ZERO..Duration::ZERO, Saver)
}

fn id(index: usize) -> Id {
    Id::from(index)
}

#[test]
fn a_start_wraps_timers_and_passes_choices_on() {
    let mut out = Out::new();
    let state = link().on_start(id(0), &None, &mut out);
    assert_eq!(*state.wrapped_state(), 0);
    assert_eq!(link().name(), "saver");
    assert!(matches!(link().wrapped_actor(), Saver));
    assert!(out
        .iter()
        .any(|c| matches!(c, Command::SetTimer(OrlTimer::Network, _))));
    assert!(out
        .iter()
        .any(|c| matches!(c, Command::SetTimer(OrlTimer::User('t'), _))));
    assert!(out
        .iter()
        .any(|c| matches!(c, Command::CancelTimer(OrlTimer::User('x')))));
    assert!(out.iter().any(
        |c| matches!(c, Command::ChooseRandom(key, choices) if key == "k" && choices == &vec!['r'])
    ));
}

#[test]
fn a_user_timer_numbers_the_message_sent_and_saves_the_link() {
    let mut out = Out::new();
    let start = link().on_start(id(0), &None, &mut out);
    let mut state = Cow::Borrowed(&start);
    let mut timer_out = Out::new();
    link().on_timeout(id(0), &mut state, &OrlTimer::User('t'), &mut timer_out);
    assert_eq!(*state.wrapped_state(), 1);
    assert!(timer_out
        .iter()
        .any(|c| matches!(c, Command::Send(dst, OrlMsg::Deliver(1, 1)) if *dst == id(1))));
    let saved = timer_out.iter().find_map(|c| match c {
        Command::Save(storage) => Some(storage.clone()),
        Command::CancelTimer(_)
        | Command::SetTimer(_, _)
        | Command::Send(_, _)
        | Command::ChooseRandom(_, _) => None,
    });
    let saved = saved.unwrap();
    assert_eq!(saved.wrapped_storage(), None);

    // The resend timer sends the message not acknowledged again.
    let resend_from = state.clone().into_owned();
    let mut resend = Cow::Borrowed(&resend_from);
    let mut resend_out = Out::new();
    link().on_timeout(id(0), &mut resend, &OrlTimer::Network, &mut resend_out);
    assert!(resend_out
        .iter()
        .any(|c| matches!(c, Command::Send(_, OrlMsg::Deliver(1, 1)))));

    // A restart from the storage keeps the sequence numbers.
    let mut restart_out = Out::new();
    let restarted = link().on_start(id(0), &Some(saved), &mut restart_out);
    let mut restarted_state = Cow::Borrowed(&restarted);
    let mut restarted_out = Out::new();
    link().on_timeout(
        id(0),
        &mut restarted_state,
        &OrlTimer::User('t'),
        &mut restarted_out,
    );
    assert!(restarted_out
        .iter()
        .any(|c| matches!(c, Command::Send(_, OrlMsg::Deliver(2, 1)))));
}

#[test]
fn an_ignored_timer_or_choice_changes_nothing() {
    let mut out = Out::new();
    let start = link().on_start(id(0), &None, &mut out);
    let mut state = Cow::Borrowed(&start);
    let mut event_out = Out::new();
    link().on_timeout(id(0), &mut state, &OrlTimer::User('x'), &mut event_out);
    link().on_random(id(0), &mut state, &'x', &mut event_out);
    assert!(matches!(state, Cow::Borrowed(_)));
    assert!(event_out.is_empty());
}

#[test]
fn a_random_choice_reaches_the_wrapped_actor_and_its_storage_is_saved() {
    let mut out = Out::new();
    let start = link().on_start(id(0), &None, &mut out);
    let mut state = Cow::Borrowed(&start);
    let mut random_out = Out::new();
    link().on_random(id(0), &mut state, &'r', &mut random_out);
    assert_eq!(*state.wrapped_state(), 10);
    let saved = random_out.iter().find_map(|c| match c {
        Command::Save(storage) => storage.wrapped_storage().copied(),
        Command::CancelTimer(_)
        | Command::SetTimer(_, _)
        | Command::Send(_, _)
        | Command::ChooseRandom(_, _) => None,
    });
    assert_eq!(saved, Some(10));
}

#[test]
fn a_message_is_delivered_once_and_acknowledged_always() {
    let mut out = Out::new();
    let start = link().on_start(id(1), &None, &mut out);
    let mut state = Cow::Borrowed(&start);
    let mut deliver_out = Out::new();
    link().on_msg(
        id(1),
        &mut state,
        id(0),
        OrlMsg::Deliver(1, 5),
        &mut deliver_out,
    );
    assert_eq!(*state.wrapped_state(), 5);
    let delivered = state.into_owned();

    // A duplicate is acknowledged and ignored.
    let mut again = Cow::Borrowed(&delivered);
    let mut again_out = Out::new();
    link().on_msg(
        id(1),
        &mut again,
        id(0),
        OrlMsg::Deliver(1, 5),
        &mut again_out,
    );
    assert_eq!(*again.wrapped_state(), 5);
    assert!(again_out
        .iter()
        .any(|c| matches!(c, Command::Send(_, OrlMsg::Ack(1)))));

    // A message the wrapped actor ignores is acknowledged, not delivered.
    let mut ignored = Cow::Borrowed(&delivered);
    let mut ignored_out = Out::new();
    link().on_msg(
        id(1),
        &mut ignored,
        id(0),
        OrlMsg::Deliver(2, 0),
        &mut ignored_out,
    );
    assert!(matches!(ignored, Cow::Borrowed(_)));
    assert_eq!(ignored_out.len(), 1);

    // An acknowledgement takes a message off the resend list.
    let mut acked = Cow::Borrowed(&delivered);
    let mut ack_out = Out::new();
    link().on_msg(id(1), &mut acked, id(0), OrlMsg::Ack(7), &mut ack_out);
    assert!(ack_out.iter().any(|c| matches!(c, Command::Save(_))));
}
