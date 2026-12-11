// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The state each action of an actor model leads to.

use crate::utils::no_op::{is_no_op, is_no_op_with_timer};
use crate::{Actor, ActorModel, ActorModelState, Envelope, Id, Network, Out};
use std::borrow::Cow;
use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;

impl<A, C, H> ActorModel<A, C, H>
where
    A: Actor,
    A::Msg: Ord,
    A::Timer: Ord,
    H: Clone + Debug + Hash,
{
    /// The state after the network loses `envelope`; `None` if `envelope`
    /// is not in flight.
    pub(crate) fn drop_msg(
        last: &ActorModelState<A, H>,
        envelope: Envelope<A::Msg>,
    ) -> Option<ActorModelState<A, H>> {
        let mut next = last.clone();
        next.network.on_drop(envelope).then_some(next)
    }

    /// The state after `msg` from `src` is delivered to `dst`; `None` if
    /// `dst` has no state or is crashed, if the delivery is a no-op on a
    /// network other than an ordered one, or if the message is not in
    /// flight.
    pub(crate) fn deliver(
        &self,
        last: &ActorModelState<A, H>,
        src: Id,
        dst: Id,
        msg: A::Msg,
    ) -> Option<ActorModelState<A, H>> {
        let index = usize::from(dst);
        let last_actor_state = last.actor_states.get(index)?;
        if last.crashed[index] {
            return None;
        }
        let mut actor_state = Cow::Borrowed(&**last_actor_state);
        let mut out = Out::new();
        self.actors[index].on_msg(dst, &mut actor_state, src, msg.clone(), &mut out);
        let ordered = matches!(self.init_network, Network::Ordered(_));
        if is_no_op(&actor_state, &out) && !ordered {
            return None;
        }
        let history = (self.record_msg_in)(&self.cfg, &last.history, Envelope::new(src, dst, &msg));

        // The delivered message leaves a network that does not duplicate.
        // This happens even when the actor and the history are unchanged,
        // which an ordered network alone counts as a step.
        let mut next = last.clone();
        if !next.network.on_deliver(Envelope::new(src, dst, msg)) {
            return None;
        }
        if let Cow::Owned(actor_state) = actor_state {
            next.actor_states[index] = Arc::new(actor_state);
        }
        if let Some(history) = history {
            next.history = history;
        }
        self.process_commands(dst, out, &mut next);
        Some(next)
    }

    /// The state after `timer` of `id` fires; `None` if the model has no
    /// actor `id`, or if the expiry is a no-op: the state unchanged, and the
    /// timer set again and nothing else.
    pub(crate) fn timeout(
        &self,
        last: &ActorModelState<A, H>,
        id: Id,
        timer: &A::Timer,
    ) -> Option<ActorModelState<A, H>> {
        let index = usize::from(id);
        let mut actor_state = Cow::Borrowed(&**last.actor_states.get(index)?);
        let mut out = Out::new();
        self.actors[index].on_timeout(id, &mut actor_state, timer, &mut out);
        if is_no_op_with_timer(&actor_state, &out, timer) {
            return None;
        }
        let mut next = last.clone();
        let _: bool = next.timers_set[index].cancel(timer);
        if let Cow::Owned(actor_state) = actor_state {
            next.actor_states[index] = Arc::new(actor_state);
        }
        self.process_commands(id, out, &mut next);
        Some(next)
    }

    /// The state after `id` crashes: its timers and random choices are gone.
    /// `None` if the model has no actor `id`.
    pub(crate) fn crash(last: &ActorModelState<A, H>, id: Id) -> Option<ActorModelState<A, H>> {
        let index = usize::from(id);
        let mut next = last.clone();
        next.timers_set.get_mut(index)?.cancel_all();
        next.random_choices[index].clear();
        next.crashed[index] = true;
        Some(next)
    }

    /// The state after the crashed `id` restarts from its storage; `None` if
    /// the model has no actor `id` or `id` is not crashed.
    pub(crate) fn recover(
        &self,
        last: &ActorModelState<A, H>,
        id: Id,
    ) -> Option<ActorModelState<A, H>> {
        let index = usize::from(id);
        if !*last.crashed.get(index)? {
            return None;
        }
        let mut out = Out::new();
        let actor_state = self.actors[index].on_start(id, &last.actor_storages[index], &mut out);
        let mut next = last.clone();
        next.actor_states[index] = Arc::new(actor_state);
        next.crashed[index] = false;
        self.process_commands(id, out, &mut next);
        Some(next)
    }

    /// The state after `actor` takes the random choice `random` offered
    /// under `key`, which is then withdrawn; `None` if the model has no
    /// actor `actor`.
    pub(crate) fn select_random(
        &self,
        last: &ActorModelState<A, H>,
        actor: Id,
        key: &str,
        random: &A::Random,
    ) -> Option<ActorModelState<A, H>> {
        let index = usize::from(actor);
        let mut actor_state = Cow::Borrowed(&**last.actor_states.get(index)?);
        let mut out = Out::new();
        self.actors[index].on_random(actor, &mut actor_state, random, &mut out);
        let mut next = last.clone();
        let _: Option<Vec<A::Random>> = next.random_choices[index].remove(key);
        if let Cow::Owned(actor_state) = actor_state {
            next.actor_states[index] = Arc::new(actor_state);
        }
        self.process_commands(actor, out, &mut next);
        Some(next)
    }
}
