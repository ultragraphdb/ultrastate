// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A message of an ordered reliable link.

/// The sequence number of a message on an ordered reliable link.
pub type Sequencer = u64;

/// A message of an [`OrlActor`](crate::OrlActor): a wrapped message with
/// its sequence number, or the acknowledgement of one.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum OrlMsg<Msg> {
    /// The wrapped message, numbered.
    Deliver(Sequencer, Msg),
    /// The message of this number was received.
    Ack(Sequencer),
}
