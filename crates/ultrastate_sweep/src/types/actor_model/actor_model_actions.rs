// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The actions an actor model's state offers.

use crate::{Actor, ActorModel, ActorModelAction, ActorModelState, Id, LossyNetwork};
use std::fmt::Debug;
use std::hash::Hash;

/// The action type of an actor model of actors `A`.
type Action<A> = ActorModelAction<<A as Actor>::Msg, <A as Actor>::Timer, <A as Actor>::Random>;

impl<A, C, H> ActorModel<A, C, H>
where
    A: Actor,
    A::Msg: Ord,
    A::Timer: Ord,
    H: Clone + Debug + Hash,
{
    /// Appends the actions of `state`, sorted: each message's loss (on a
    /// lossy network) and delivery (to an actor of the model), each timer's
    /// expiry, each crash (below the bound of crashes) and recovery, and
    /// each random choice.
    pub(crate) fn offered_actions(
        &self,
        state: &ActorModelState<A, H>,
        actions: &mut Vec<Action<A>>,
    ) {
        for envelope in state.network.iter_deliverable() {
            if self.lossy_network == LossyNetwork::Yes {
                actions.push(ActorModelAction::Drop(envelope.to_cloned_msg()));
            }
            if usize::from(envelope.dst()) < self.actors.len() {
                actions.push(ActorModelAction::Deliver {
                    src: envelope.src(),
                    dst: envelope.dst(),
                    msg: (*envelope.msg()).clone(),
                });
            }
        }
        for (index, timers) in state.timers_set.iter().enumerate() {
            for timer in timers.iter() {
                actions.push(ActorModelAction::Timeout(Id::from(index), timer.clone()));
            }
        }
        let crashed = state.crashed.iter().filter(|crashed| **crashed).count();
        for (index, is_crashed) in state.crashed.iter().enumerate() {
            if *is_crashed {
                actions.push(ActorModelAction::Recover(Id::from(index)));
            } else if crashed < self.max_crashes {
                actions.push(ActorModelAction::Crash(Id::from(index)));
            }
        }
        for (index, choices) in state.random_choices.iter().enumerate() {
            for (key, randoms) in choices.map().iter() {
                for random in randoms {
                    actions.push(ActorModelAction::SelectRandom {
                        actor: Id::from(index),
                        key: key.clone(),
                        random: random.clone(),
                    });
                }
            }
        }
        // Paths are kept as action indices, so the order must not vary;
        // timers and random choices are kept in hash sets, so sort.
        actions.sort_unstable();
    }
}
