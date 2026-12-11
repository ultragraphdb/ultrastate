// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The commands of an actor applied to the model's state.

use crate::{Actor, ActorModel, ActorModelState, Command, Envelope, Id, Out, Timers};
use std::fmt::Debug;
use std::hash::Hash;

impl<A, C, H> ActorModel<A, C, H>
where
    A: Actor,
    A::Msg: Ord,
    A::Timer: Ord,
    H: Clone + Debug + Hash,
{
    /// Applies the `commands` of actor `id` to `state`: sends messages
    /// (recording them in the history), sets and cancels timers, offers
    /// random choices and saves storage.
    pub(crate) fn process_commands(
        &self,
        id: Id,
        commands: Out<A>,
        state: &mut ActorModelState<A, H>,
    ) {
        let index = usize::from(id);
        for command in commands {
            match command {
                Command::Send(dst, msg) => {
                    let envelope = Envelope::new(id, dst, &msg);
                    if let Some(history) =
                        (self.record_msg_out)(&self.cfg, &state.history, envelope)
                    {
                        state.history = history;
                    }
                    state.network.send(Envelope::new(id, dst, msg));
                }
                Command::SetTimer(timer, _) => {
                    // The actor's state may not exist yet: size by index.
                    if state.timers_set.len() <= index {
                        state.timers_set.resize_with(index + 1, Timers::new);
                    }
                    let _: bool = state.timers_set[index].set(timer);
                }
                Command::CancelTimer(timer) => {
                    let _: bool = state.timers_set[index].cancel(&timer);
                }
                Command::ChooseRandom(key, random) => {
                    if random.is_empty() {
                        let _: Option<Vec<A::Random>> = state.random_choices[index].remove(&key);
                    } else {
                        state.random_choices[index].insert(key, random);
                    }
                }
                Command::Save(storage) => {
                    // The actor's state may not exist yet: size by index.
                    if state.actor_storages.len() <= index {
                        state.actor_storages.resize_with(index + 1, || None);
                    }
                    state.actor_storages[index] = Some(storage);
                }
            }
        }
    }
}
