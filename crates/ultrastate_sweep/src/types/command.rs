// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An effect an actor asks for.

use crate::Id;
use std::ops::Range;
use std::time::Duration;

/// An effect an actor asks for in its [`Out`](crate::Out).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Command<Msg, Timer, Random, Storage> {
    /// Cancels the timer.
    CancelTimer(Timer),
    /// Sets the timer to fire within the range of durations. An
    /// [`ActorModel`](crate::ActorModel) ignores the durations: a set timer
    /// may fire at any step.
    SetTimer(Timer, Range<Duration>),
    /// Sends the message to the actor.
    Send(Id, Msg),
    /// Offers the random choices under the key; an empty list withdraws
    /// them.
    ChooseRandom(String, Vec<Random>),
    /// Saves the storage, which survives a crash.
    Save(Storage),
}
