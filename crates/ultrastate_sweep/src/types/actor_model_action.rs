// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An action of an actor model.

use crate::{Envelope, Id};

/// An action of an [`ActorModel`](crate::ActorModel). The model offers its
/// actions sorted: by variant in the order declared here, then by field.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ActorModelAction<Msg, Timer, Random> {
    /// The network loses the message.
    Drop(Envelope<Msg>),
    /// The network delivers `msg` from `src` to `dst`.
    Deliver {
        /// The sender.
        src: Id,
        /// The recipient.
        dst: Id,
        /// The message.
        msg: Msg,
    },
    /// The actor's timer fires.
    Timeout(Id, Timer),
    /// The actor crashes: it loses its timers and random choices, and keeps
    /// its storage.
    Crash(Id),
    /// The crashed actor restarts from its storage.
    Recover(Id),
    /// The actor's random choice under `key` is `random`.
    SelectRandom {
        /// The actor.
        actor: Id,
        /// The key the choices were offered under.
        key: String,
        /// The choice taken.
        random: Random,
    },
}
