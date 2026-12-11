// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A choice of actors as an actor.

use choice::{choice, Choice};
use std::borrow::Cow;
use ultrastate_sweep::{Actor, ActorModel, Expectation, Id, Model, Network, Out, StateRecorder};

#[derive(Clone)]
struct A {
    b: Id,
}
impl Actor for A {
    type State = u8;
    type Msg = ();
    type Timer = ();
    type Random = ();
    type Storage = ();
    fn on_start(&self, _: Id, _: &Option<Self::Storage>, _: &mut Out<Self>) -> Self::State {
        1
    }
    fn on_msg(&self, _: Id, state: &mut Cow<Self::State>, _: Id, _: Self::Msg, o: &mut Out<Self>) {
        *state.to_mut() = state.wrapping_add(1);
        o.send(self.b, ());
    }
}

#[derive(Clone)]
struct B {
    c: Id,
}
impl Actor for B {
    type State = char;
    type Msg = ();
    type Timer = ();
    type Random = ();
    type Storage = ();
    fn on_start(&self, _: Id, _: &Option<Self::Storage>, _: &mut Out<Self>) -> Self::State {
        'a'
    }
    fn on_msg(&self, _: Id, state: &mut Cow<Self::State>, _: Id, _: Self::Msg, o: &mut Out<Self>) {
        *state.to_mut() = (**state as u8).wrapping_add(1) as char;
        o.send(self.c, ());
    }
}

#[derive(Clone)]
struct C {
    a: Id,
}
impl Actor for C {
    type State = String;
    type Msg = ();
    type Timer = ();
    type Random = ();
    type Storage = ();
    fn on_start(&self, _: Id, _: &Option<Self::Storage>, o: &mut Out<Self>) -> Self::State {
        o.send(self.a, ());
        "I".to_string()
    }
    fn on_msg(&self, _: Id, state: &mut Cow<Self::State>, _: Id, _: Self::Msg, o: &mut Out<Self>) {
        state.to_mut().push('I');
        o.send(self.a, ());
    }
}

#[test]
fn choice_correctly_implements_actor() {
    let sys = ActorModel::<choice![A, B, C], (), u8>::new((), 0)
        .actor(Choice::new(A { b: Id::from(1) }))
        .actor(Choice::new(B { c: Id::from(2) }).or())
        .actor(Choice::new(C { a: Id::from(0) }).or().or())
        .init_network(Network::new_unordered_nonduplicating([]))
        .record_msg_out(|_, out_count, _| Some(out_count + 1))
        .property(Expectation::Always, "true", |_, _| true)
        .within_boundary(|_, state| *state.history() < 8);

    let (recorder, accessor) = StateRecorder::new_with_accessor();

    let _checker = sys.checker().visitor(recorder).spawn_dfs().join();

    type StateVector = choice![u8, char, String];
    let states: Vec<Vec<StateVector>> = accessor()
        .into_iter()
        .map(|s| s.actor_states().iter().map(|a| (**a).clone()).collect())
        .collect();
    assert_eq!(
        states,
        vec![
            // Init.
            vec![
                Choice::new(1),
                Choice::new('a').or(),
                Choice::new("I".to_string()).or().or(),
            ],
            // Then deliver to A.
            vec![
                Choice::new(2),
                Choice::new('a').or(),
                Choice::new("I".to_string()).or().or(),
            ],
            // Then deliver to B.
            vec![
                Choice::new(2),
                Choice::new('b').or(),
                Choice::new("I".to_string()).or().or(),
            ],
            // Then deliver to C.
            vec![
                Choice::new(2),
                Choice::new('b').or(),
                Choice::new("II".to_string()).or().or(),
            ],
            // Then deliver to A again.
            vec![
                Choice::new(3),
                Choice::new('b').or(),
                Choice::new("II".to_string()).or().or(),
            ],
            // Then deliver to B again.
            vec![
                Choice::new(3),
                Choice::new('c').or(),
                Choice::new("II".to_string()).or().or(),
            ],
            // Then deliver to C again.
            vec![
                Choice::new(3),
                Choice::new('c').or(),
                Choice::new("III".to_string()).or().or(),
            ],
        ]
    );
}
