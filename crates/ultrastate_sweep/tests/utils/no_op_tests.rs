// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Whether a handler changed nothing; and the commands of an `Out`.

use crate::utils_tests::ping_pong::{PingPongActor, PingPongMsg};
use std::borrow::Cow;
use ultrastate_sweep::{is_no_op, is_no_op_with_timer, model_timeout, Command, Id, Out};

/// An actor whose timer is `()`.
type A = Vec<(Id, char)>;

#[test]
fn a_borrowed_state_and_no_command_is_a_no_op() {
    let state = 0_u32;
    let mut out = Out::<PingPongActor>::new();
    assert!(is_no_op(&Cow::Borrowed(&state), &out));
    assert!(!is_no_op(&Cow::Owned(state), &out));
    out.send(Id::from(0_usize), PingPongMsg::Ping(0));
    assert!(!is_no_op(&Cow::Borrowed(&state), &out));
}

#[test]
fn setting_the_timer_again_alone_is_a_no_op() {
    let state = 0_usize;
    let mut out = Out::<A>::new();
    out.set_timer((), model_timeout());
    assert!(is_no_op_with_timer(&Cow::Borrowed(&state), &out, &()));
    assert!(!is_no_op_with_timer(&Cow::Owned(state), &out, &()));
    out.cancel_timer(());
    assert!(!is_no_op_with_timer(&Cow::Borrowed(&state), &out, &()));
    assert!(!is_no_op_with_timer(
        &Cow::Borrowed(&state),
        &Out::<A>::new(),
        &()
    ));
}

#[test]
fn an_out_holds_its_commands_in_order() {
    let mut out = Out::<A>::default();
    out.send(Id::from(1_usize), 'a');
    out.broadcast(&Id::vec_from([2_usize, 3]), &'b');
    out.choose_random("key", vec![()]);
    out.remove_random("key");
    out.save(());
    let mut other = Out::<A>::new();
    other.cancel_timer(());
    out.append(&mut other);
    assert!(other.is_empty());
    assert_eq!(out.len(), 7);
    assert_eq!(format!("{out:?}").matches("Send").count(), 3);
    let commands: Vec<_> = out.into_iter().collect();
    assert_eq!(
        commands[3],
        Command::ChooseRandom("key".to_owned(), vec![()])
    );
    assert_eq!(commands[4], Command::ChooseRandom("key".to_owned(), vec![]));
    let rebuilt: Out<A> = commands.into_iter().collect();
    assert_eq!(rebuilt.len(), 7);
}
