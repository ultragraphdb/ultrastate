// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An ordered reliable link: an actor wrapped so that its messages to each
//! peer arrive once each, in the order sent, over a network that loses,
//! duplicates and reorders.

mod orl_actor_actor;

use crate::Actor;
use std::ops::Range;
use std::time::Duration;

/// An actor wrapped in an ordered reliable link, after the "perfect link"
/// of Cachin, Guerraoui and Rodrigues, *Introduction to Reliable and
/// Secure Distributed Programming*, with ordering added.
///
/// The link numbers each message, resends those not acknowledged at each
/// expiry of its resend timer, acknowledges each message it receives, and
/// delivers to the wrapped actor only a message numbered above the last it
/// delivered from that peer. Messages between one pair keep their order;
/// messages of different pairs do not. Its sequence numbers are saved, so
/// that the link survives a crash. [`Network::new_ordered`](crate::Network::new_ordered)
/// gives the same guarantee with fewer states.
#[derive(Clone)]
pub struct OrlActor<A: Actor> {
    resend_interval: Range<Duration>,
    wrapped_actor: A,
}

impl<A: Actor> OrlActor<A> {
    /// `wrapped_actor` in a link that resends every `resend_interval`.
    pub fn new(resend_interval: Range<Duration>, wrapped_actor: A) -> Self {
        Self {
            resend_interval,
            wrapped_actor,
        }
    }

    /// `wrapped_actor` in a link that resends every one to two seconds.
    pub fn with_default_timeout(wrapped_actor: A) -> Self {
        Self::new(
            Duration::from_secs(1)..Duration::from_secs(2),
            wrapped_actor,
        )
    }

    /// The wrapped actor.
    pub fn wrapped_actor(&self) -> &A {
        &self.wrapped_actor
    }
}
