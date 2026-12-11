// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An actor: a state machine that reacts to messages, timers and random
//! choices.

mod actor_choice;

use crate::{Id, Out};
use std::borrow::Cow;
use std::fmt::Debug;
use std::hash::Hash;

/// A state machine that starts, then reacts to messages, timer expiries and
/// random choices by changing its state and asking for effects in its
/// [`Out`]. An [`ActorModel`](crate::ActorModel) explores every order of
/// those events.
///
/// The handlers take the state as a [`Cow`]: a handler that leaves it
/// borrowed and asks for no effect is a no-op, which the model does not
/// count as a step.
pub trait Actor: Sized {
    /// The messages the actor sends and receives.
    type Msg: Clone + Debug + Eq + Hash;

    /// The actor's timers.
    type Timer: Clone + Debug + Eq + Hash;

    /// The actor's state.
    type State: Clone + Debug + PartialEq + Hash;

    /// What the actor saves to survive a crash.
    type Storage: Clone + Debug + PartialEq + Hash;

    /// The random choices the actor offers.
    type Random: Clone + Debug + Eq + Hash + Ord;

    /// The state of the actor `id` when it starts, or restarts with the
    /// `storage` it saved.
    fn on_start(&self, id: Id, storage: &Option<Self::Storage>, o: &mut Out<Self>) -> Self::State;

    /// Handles `msg` from `src`. Does nothing by default.
    fn on_msg(
        &self,
        _id: Id,
        _state: &mut Cow<'_, Self::State>,
        _src: Id,
        _msg: Self::Msg,
        _o: &mut Out<Self>,
    ) {
    }

    /// Handles the expiry of `timer`. Does nothing by default.
    fn on_timeout(
        &self,
        _id: Id,
        _state: &mut Cow<'_, Self::State>,
        _timer: &Self::Timer,
        _o: &mut Out<Self>,
    ) {
    }

    /// Handles the random choice `random`. Does nothing by default.
    fn on_random(
        &self,
        _id: Id,
        _state: &mut Cow<'_, Self::State>,
        _random: &Self::Random,
        _o: &mut Out<Self>,
    ) {
    }

    /// The actor's name; empty by default.
    fn name(&self) -> String {
        String::new()
    }
}
