// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Each handler of a choice of actors reaches the actor chosen, and a
//! handler that changes nothing leaves the state borrowed.

use choice::{Choice, Never};
use std::borrow::Cow;
use ultrastate_sweep::{Actor, Command, Id, Out};

/// An actor that counts the events it handles and echoes them as `tag`.
#[derive(Clone)]
struct Counter {
    tag: char,
    /// Whether it ignores every event.
    idle: bool,
}

impl Actor for Counter {
    type Msg = char;
    type State = u8;
    type Timer = char;
    type Random = char;
    type Storage = ();

    fn on_start(&self, id: Id, _storage: &Option<()>, o: &mut Out<Self>) -> u8 {
        o.send(id, self.tag);
        0
    }

    fn on_msg(&self, id: Id, state: &mut Cow<'_, u8>, _src: Id, _msg: char, o: &mut Out<Self>) {
        self.count(id, state, o);
    }

    fn on_timeout(&self, id: Id, state: &mut Cow<'_, u8>, _timer: &char, o: &mut Out<Self>) {
        self.count(id, state, o);
    }

    fn on_random(&self, id: Id, state: &mut Cow<'_, u8>, _random: &char, o: &mut Out<Self>) {
        self.count(id, state, o);
    }

    fn name(&self) -> String {
        self.tag.to_string()
    }
}

impl Counter {
    fn count(&self, id: Id, state: &mut Cow<'_, u8>, o: &mut Out<Self>) {
        if !self.idle {
            *state.to_mut() += 1;
            o.send(id, self.tag);
        }
    }
}

type Pair = Choice<Counter, Choice<Counter, Never>>;

/// Runs each handler of `actor` from its start, and returns the states
/// and the number of commands.
fn handle_all<A>(actor: &A) -> (Vec<A::State>, usize)
where
    A: Actor<Msg = char, Timer = char, Random = char>,
{
    let id = Id::from(0_usize);
    let mut out = Out::new();
    let start = actor.on_start(id, &None, &mut out);
    let mut states = vec![start.clone()];
    let mut state = Cow::Borrowed(&start);
    actor.on_msg(id, &mut state, id, 'm', &mut out);
    states.push(state.into_owned());
    let mut timeout_state = Cow::Borrowed(&start);
    actor.on_timeout(id, &mut timeout_state, &'t', &mut out);
    states.push(timeout_state.into_owned());
    let mut random_state = Cow::Borrowed(&start);
    actor.on_random(id, &mut random_state, &'r', &mut out);
    states.push(random_state.into_owned());
    (states, out.len())
}

#[test]
fn each_handler_reaches_the_left_actor() {
    let left: Pair = Choice::new(Counter {
        tag: 'L',
        idle: false,
    });
    assert_eq!(left.name(), "L");
    let (states, commands) = handle_all(&left);
    assert_eq!(commands, 4);
    assert!(states[1..].iter().all(|s| *s == Choice::new(1)));
}

#[test]
fn each_handler_reaches_the_right_actor() {
    let right: Pair = Choice::new(Counter {
        tag: 'R',
        idle: false,
    })
    .or();
    assert_eq!(right.name(), "R");
    let (states, commands) = handle_all(&right);
    assert_eq!(commands, 4);
    assert!(states[1..].iter().all(|s| *s == Choice::new(1).or()));
}

#[test]
fn a_single_choice_passes_each_event_on() {
    let single: Choice<Counter, Never> = Choice::new(Counter {
        tag: 'S',
        idle: false,
    });
    assert_eq!(single.name(), "S");
    let (states, commands) = handle_all(&single);
    assert_eq!(commands, 4);
    assert!(states[1..].iter().all(|s| *s == Choice::new(1)));
}

#[test]
fn an_idle_choice_leaves_the_state_borrowed() {
    let id = Id::from(0_usize);
    for actor in [
        Choice::new(Counter {
            tag: 'L',
            idle: true,
        }),
        Choice::new(Counter {
            tag: 'R',
            idle: true,
        })
        .or(),
    ] {
        let pair: Pair = actor;
        let mut out = Out::new();
        let start = pair.on_start(id, &None, &mut out);
        let mut state = Cow::Borrowed(&start);
        pair.on_msg(id, &mut state, id, 'm', &mut out);
        pair.on_timeout(id, &mut state, &'t', &mut out);
        pair.on_random(id, &mut state, &'r', &mut out);
        assert!(matches!(state, Cow::Borrowed(_)));
        assert!(matches!(out[0], Command::Send(_, _)));
    }
    let single: Choice<Counter, Never> = Choice::new(Counter {
        tag: 'S',
        idle: true,
    });
    let mut out = Out::new();
    let start = single.on_start(id, &None, &mut out);
    let mut state = Cow::Borrowed(&start);
    single.on_msg(id, &mut state, id, 'm', &mut out);
    single.on_timeout(id, &mut state, &'t', &mut out);
    single.on_random(id, &mut state, &'r', &mut out);
    assert!(matches!(state, Cow::Borrowed(_)));
}

/// An actor with only the handlers required.
struct Minimal;

impl Actor for Minimal {
    type Msg = ();
    type State = ();
    type Timer = ();
    type Random = ();
    type Storage = ();

    fn on_start(&self, _id: Id, _storage: &Option<()>, _o: &mut Out<Self>) {}
}

#[test]
fn the_default_handlers_do_nothing() {
    let id = Id::from(0_usize);
    let mut out = Out::new();
    Minimal.on_start(id, &None, &mut out);
    let mut state = Cow::Borrowed(&());
    Minimal.on_msg(id, &mut state, id, (), &mut out);
    Minimal.on_timeout(id, &mut state, &(), &mut out);
    Minimal.on_random(id, &mut state, &(), &mut out);
    assert!(matches!(state, Cow::Borrowed(_)));
    assert!(out.is_empty());
    assert_eq!(Minimal.name(), "");
}
