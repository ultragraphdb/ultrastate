// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A message with its source and destination.

mod envelope_rewrite;

use crate::Id;

/// A message `msg` from `src` to `dst`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Envelope<Msg> {
    src: Id,
    dst: Id,
    msg: Msg,
}

impl<Msg> Envelope<Msg> {
    /// The message `msg` from `src` to `dst`.
    pub fn new(src: Id, dst: Id, msg: Msg) -> Self {
        Self { src, dst, msg }
    }

    /// The sender.
    pub fn src(&self) -> Id {
        self.src
    }

    /// The recipient.
    pub fn dst(&self) -> Id {
        self.dst
    }

    /// The message.
    pub fn msg(&self) -> &Msg {
        &self.msg
    }

    /// The message, by value.
    pub fn into_msg(self) -> Msg {
        self.msg
    }

    /// The envelope holding a reference to the message.
    pub fn borrowed(&self) -> Envelope<&Msg> {
        Envelope::new(self.src, self.dst, &self.msg)
    }
}

impl<Msg: Clone> Envelope<&Msg> {
    /// The envelope holding a copy of the message.
    pub fn to_cloned_msg(&self) -> Envelope<Msg> {
        Envelope::new(self.src, self.dst, self.msg.clone())
    }
}
