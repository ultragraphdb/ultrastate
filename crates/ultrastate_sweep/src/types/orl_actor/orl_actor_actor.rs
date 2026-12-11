// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An ordered reliable link as an actor.

use crate::utils::no_op::is_no_op;
use crate::{
    Actor, Command, HashableHashMap, Id, OrlActor, OrlMsg, OrlState, OrlStorage, OrlTimer, Out,
};
use std::borrow::Cow;

impl<A: Actor> Actor for OrlActor<A> {
    type Msg = OrlMsg<A::Msg>;
    type State = OrlState<A::Msg, A::State, A::Storage>;
    type Timer = OrlTimer<A::Timer>;
    type Random = A::Random;
    type Storage = OrlStorage<A::Msg, A::Storage>;

    fn on_start(&self, id: Id, storage: &Option<Self::Storage>, o: &mut Out<Self>) -> Self::State {
        o.set_timer(OrlTimer::Network, self.resend_interval.clone());
        let (next_send_seq, msgs_pending_ack, last_delivered_seqs, wrapped_storage) = match storage
        {
            Some(saved) => (
                saved.next_send_seq,
                saved.msgs_pending_ack.clone(),
                saved.last_delivered_seqs.clone(),
                saved.wrapped_storage.clone(),
            ),
            None => (1, HashableHashMap::new(), HashableHashMap::new(), None),
        };
        let mut wrapped_out = Out::new();
        let wrapped_state = self
            .wrapped_actor
            .on_start(id, &wrapped_storage, &mut wrapped_out);
        let mut state = OrlState {
            next_send_seq,
            msgs_pending_ack,
            last_delivered_seqs,
            wrapped_state,
            wrapped_storage,
        };
        process_output(&mut state, wrapped_out, o);
        state
    }

    fn on_msg(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        src: Id,
        msg: Self::Msg,
        o: &mut Out<Self>,
    ) {
        match msg {
            OrlMsg::Deliver(seq, wrapped_msg) => {
                // Acknowledge every copy, so that the sender stops resending.
                o.send(src, OrlMsg::Ack(seq));
                if seq <= state.last_delivered_seqs.get(&src).copied().unwrap_or(0) {
                    return;
                }
                let mut wrapped_state = Cow::Borrowed(&state.wrapped_state);
                let mut wrapped_out = Out::new();
                self.wrapped_actor.on_msg(
                    id,
                    &mut wrapped_state,
                    src,
                    wrapped_msg,
                    &mut wrapped_out,
                );
                if is_no_op(&wrapped_state, &wrapped_out) {
                    return;
                }
                if let Cow::Owned(wrapped_state) = wrapped_state {
                    *state = Cow::Owned(OrlState {
                        next_send_seq: state.next_send_seq,
                        msgs_pending_ack: state.msgs_pending_ack.clone(),
                        last_delivered_seqs: state.last_delivered_seqs.clone(),
                        wrapped_state,
                        wrapped_storage: state.wrapped_storage.clone(),
                    });
                }
                let _: Option<u64> = state.to_mut().last_delivered_seqs.insert(src, seq);
                process_output(state.to_mut(), wrapped_out, o);
            }
            OrlMsg::Ack(seq) => {
                let _: Option<(Id, A::Msg)> = state.to_mut().msgs_pending_ack.remove(&seq);
            }
        }
        o.save(state.storage());
    }

    fn on_timeout(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        timer: &Self::Timer,
        o: &mut Out<Self>,
    ) {
        match timer {
            OrlTimer::Network => {
                o.set_timer(OrlTimer::Network, self.resend_interval.clone());
                for (seq, (dst, msg)) in state.msgs_pending_ack.iter() {
                    o.send(*dst, OrlMsg::Deliver(*seq, msg.clone()));
                }
            }
            OrlTimer::User(timer) => {
                let mut wrapped_state = Cow::Borrowed(&state.wrapped_state);
                let mut wrapped_out = Out::new();
                self.wrapped_actor
                    .on_timeout(id, &mut wrapped_state, timer, &mut wrapped_out);
                let changed = owned(wrapped_state);
                apply_wrapped(state, changed, wrapped_out, o);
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
        let mut wrapped_state = Cow::Borrowed(&state.wrapped_state);
        let mut wrapped_out = Out::new();
        self.wrapped_actor
            .on_random(id, &mut wrapped_state, random, &mut wrapped_out);
        let changed = owned(wrapped_state);
        apply_wrapped(state, changed, wrapped_out, o);
    }

    fn name(&self) -> String {
        self.wrapped_actor.name()
    }
}

/// The state a handler left owned, if it changed it.
fn owned<S: Clone>(state: Cow<'_, S>) -> Option<S> {
    match state {
        Cow::Borrowed(_) => None,
        Cow::Owned(state) => Some(state),
    }
}

/// Puts the wrapped actor's `changed` state, if any, in the link's state
/// and applies its commands, unless the handler changed nothing.
fn apply_wrapped<A: Actor>(
    state: &mut Cow<'_, OrlState<A::Msg, A::State, A::Storage>>,
    changed: Option<A::State>,
    wrapped_out: Out<A>,
    o: &mut Out<OrlActor<A>>,
) {
    if changed.is_none() && wrapped_out.is_empty() {
        return;
    }
    let link = state.to_mut();
    if let Some(wrapped_state) = changed {
        link.wrapped_state = wrapped_state;
    }
    process_output(link, wrapped_out, o);
}

/// Applies the wrapped actor's commands through the link: numbers and
/// records each message sent, wraps its timers, passes on its random
/// choices, and saves the link's storage when it changed.
fn process_output<A: Actor>(
    state: &mut OrlState<A::Msg, A::State, A::Storage>,
    wrapped_out: Out<A>,
    o: &mut Out<OrlActor<A>>,
) {
    let mut should_save = false;
    for command in wrapped_out {
        match command {
            Command::CancelTimer(timer) => o.cancel_timer(OrlTimer::User(timer)),
            Command::SetTimer(timer, duration) => o.set_timer(OrlTimer::User(timer), duration),
            Command::Send(dst, msg) => {
                o.send(dst, OrlMsg::Deliver(state.next_send_seq, msg.clone()));
                let _: Option<(Id, A::Msg)> = state
                    .msgs_pending_ack
                    .insert(state.next_send_seq, (dst, msg));
                state.next_send_seq += 1;
                should_save = true;
            }
            Command::ChooseRandom(key, random) => o.choose_random(key, random),
            Command::Save(storage) => {
                state.wrapped_storage = Some(storage);
                should_save = true;
            }
        }
    }
    if should_save {
        o.save(state.storage());
    }
}
