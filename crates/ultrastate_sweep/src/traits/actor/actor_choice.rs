// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A choice of actors is an actor: the one chosen handles each event, so
//! that one model holds actors of several types under static dispatch.

use crate::{Actor, Id, Out};
use choice::{Choice, Never};
use std::borrow::Cow;
use std::fmt::Debug;
use std::hash::Hash;

impl<A> Actor for Choice<A, Never>
where
    A: Actor,
{
    type Msg = A::Msg;
    type State = Choice<A::State, Never>;
    type Timer = A::Timer;
    type Random = A::Random;
    type Storage = A::Storage;

    fn on_start(&self, id: Id, storage: &Option<Self::Storage>, o: &mut Out<Self>) -> Self::State {
        let mut out = Out::new();
        let state = self.get().on_start(id, storage, &mut out);
        o.append(&mut out);
        Choice::new(state)
    }

    fn on_msg(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        src: Id,
        msg: Self::Msg,
        o: &mut Out<Self>,
    ) {
        let mut inner = Cow::Borrowed(state.get());
        let mut out = Out::new();
        self.get().on_msg(id, &mut inner, src, msg, &mut out);
        o.append(&mut out);
        if let Cow::Owned(inner) = inner {
            *state = Cow::Owned(Choice::new(inner));
        }
    }

    fn on_timeout(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        timer: &Self::Timer,
        o: &mut Out<Self>,
    ) {
        let mut inner = Cow::Borrowed(state.get());
        let mut out = Out::new();
        self.get().on_timeout(id, &mut inner, timer, &mut out);
        o.append(&mut out);
        if let Cow::Owned(inner) = inner {
            *state = Cow::Owned(Choice::new(inner));
        }
    }

    fn on_random(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        random: &Self::Random,
        o: &mut Out<Self>,
    ) {
        let mut inner = Cow::Borrowed(state.get());
        let mut out = Out::new();
        self.get().on_random(id, &mut inner, random, &mut out);
        o.append(&mut out);
        if let Cow::Owned(inner) = inner {
            *state = Cow::Owned(Choice::new(inner));
        }
    }

    fn name(&self) -> String {
        self.get().name()
    }
}

/// Runs `$handle` with `$s` bound to the inner state `$inner` of one side
/// of a choice, borrowed in a `Cow`, and puts its new state, if any, back on that side
/// with `$wrap`; `$out` is the side's `Out`, appended to `$o`.
macro_rules! on_side {
    ($state:ident, $inner:ident, $wrap:path, $o:ident, |$s:ident, $out:ident| $handle:expr) => {{
        let mut borrowed = Cow::Borrowed($inner);
        let $s = &mut borrowed;
        let mut $out = Out::new();
        $handle;
        if let Cow::Owned(next) = borrowed {
            *$state = Cow::Owned($wrap(next));
        }
        $o.append(&mut $out);
    }};
}

impl<Msg, Timer, Random, Storage, A1, A2> Actor for Choice<A1, A2>
where
    Msg: Clone + Debug + Eq + Hash,
    Timer: Clone + Debug + Eq + Hash,
    Random: Clone + Debug + Eq + Hash + Ord,
    Storage: Clone + Debug + Eq + Hash,
    A1: Actor<Msg = Msg, Timer = Timer, Storage = Storage, Random = Random>,
    A2: Actor<Msg = Msg, Timer = Timer, Storage = Storage, Random = Random>,
{
    type Msg = Msg;
    type State = Choice<A1::State, A2::State>;
    type Timer = Timer;
    type Random = Random;
    type Storage = Storage;

    fn on_start(&self, id: Id, storage: &Option<Self::Storage>, o: &mut Out<Self>) -> Self::State {
        match self {
            Choice::L(actor) => {
                let mut out = Out::new();
                let state = actor.on_start(id, storage, &mut out);
                o.append(&mut out);
                Choice::L(state)
            }
            Choice::R(actor) => {
                let mut out = Out::new();
                let state = actor.on_start(id, storage, &mut out);
                o.append(&mut out);
                Choice::R(state)
            }
        }
    }

    fn on_msg(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        src: Id,
        msg: Self::Msg,
        o: &mut Out<Self>,
    ) {
        match (self, &**state) {
            (Choice::L(actor), Choice::L(inner)) => {
                on_side!(state, inner, Choice::L, o, |s, out| actor
                    .on_msg(id, s, src, msg, &mut out));
            }
            (Choice::R(actor), Choice::R(inner)) => {
                on_side!(state, inner, Choice::R, o, |s, out| actor
                    .on_msg(id, s, src, msg, &mut out));
            }
            (Choice::L(_), Choice::R(_)) | (Choice::R(_), Choice::L(_)) => {
                unreachable!("an actor's state is on the side of the actor")
            }
        }
    }

    fn on_timeout(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        timer: &Self::Timer,
        o: &mut Out<Self>,
    ) {
        match (self, &**state) {
            (Choice::L(actor), Choice::L(inner)) => {
                on_side!(state, inner, Choice::L, o, |s, out| actor
                    .on_timeout(id, s, timer, &mut out));
            }
            (Choice::R(actor), Choice::R(inner)) => {
                on_side!(state, inner, Choice::R, o, |s, out| actor
                    .on_timeout(id, s, timer, &mut out));
            }
            (Choice::L(_), Choice::R(_)) | (Choice::R(_), Choice::L(_)) => {
                unreachable!("an actor's state is on the side of the actor")
            }
        }
    }

    fn on_random(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        random: &Self::Random,
        o: &mut Out<Self>,
    ) {
        match (self, &**state) {
            (Choice::L(actor), Choice::L(inner)) => {
                on_side!(state, inner, Choice::L, o, |s, out| actor
                    .on_random(id, s, random, &mut out));
            }
            (Choice::R(actor), Choice::R(inner)) => {
                on_side!(state, inner, Choice::R, o, |s, out| actor
                    .on_random(id, s, random, &mut out));
            }
            (Choice::L(_), Choice::R(_)) | (Choice::R(_), Choice::L(_)) => {
                unreachable!("an actor's state is on the side of the actor")
            }
        }
    }

    fn name(&self) -> String {
        match self {
            Choice::L(actor) => actor.name(),
            Choice::R(actor) => actor.name(),
        }
    }
}
