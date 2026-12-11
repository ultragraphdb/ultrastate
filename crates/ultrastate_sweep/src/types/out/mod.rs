// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The effects an actor asks for while handling an event.

mod out_traits;

use crate::{Actor, Command, Id};
use std::ops::Range;
use std::time::Duration;

/// The command type of actor `A`.
pub type ActorCommand<A> =
    Command<<A as Actor>::Msg, <A as Actor>::Timer, <A as Actor>::Random, <A as Actor>::Storage>;

/// The [`Command`]s an actor asks for while handling an event, in order.
pub struct Out<A: Actor>(Vec<ActorCommand<A>>);

impl<A: Actor> Out<A> {
    /// No commands.
    pub fn new() -> Self {
        Self(Vec::new())
    }

    /// Moves the commands of `other` to the end of these.
    pub fn append<B>(&mut self, other: &mut Out<B>)
    where
        B: Actor<Msg = A::Msg, Timer = A::Timer, Random = A::Random, Storage = A::Storage>,
    {
        self.0.append(&mut other.0);
    }

    /// Sets `timer` to fire within `duration`.
    pub fn set_timer(&mut self, timer: A::Timer, duration: Range<Duration>) {
        self.0.push(Command::SetTimer(timer, duration));
    }

    /// Cancels `timer`.
    pub fn cancel_timer(&mut self, timer: A::Timer) {
        self.0.push(Command::CancelTimer(timer));
    }

    /// Sends `msg` to `recipient`.
    pub fn send(&mut self, recipient: Id, msg: A::Msg) {
        self.0.push(Command::Send(recipient, msg));
    }

    /// Sends a copy of `msg` to each of `recipients`.
    pub fn broadcast<'a>(&mut self, recipients: impl IntoIterator<Item = &'a Id>, msg: &A::Msg)
    where
        A::Msg: Clone,
    {
        for recipient in recipients {
            self.send(*recipient, msg.clone());
        }
    }

    /// Offers `random` under `key`: each is a next action of the model, and
    /// the actor's [`Actor::on_random`] receives the one taken.
    pub fn choose_random(&mut self, key: impl Into<String>, random: Vec<A::Random>) {
        self.0.push(Command::ChooseRandom(key.into(), random));
    }

    /// Withdraws the random choices under `key`.
    pub fn remove_random(&mut self, key: impl Into<String>) {
        self.0.push(Command::ChooseRandom(key.into(), Vec::new()));
    }

    /// Saves `storage`, which survives a crash.
    pub fn save(&mut self, storage: A::Storage) {
        self.0.push(Command::Save(storage));
    }

    /// Whether there are no commands.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
