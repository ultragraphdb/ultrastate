// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A message as the bytes of one datagram: its kind, its addressee and its sender.

use election::{Message, MessageCase};

/// The bytes of a message.
pub(crate) const LENGTH: usize = 3;

/// The bytes of `message`.
pub(crate) fn encode(message: Message) -> [u8; LENGTH] {
    let (kind, to, from) = match message.case() {
        MessageCase::Ask { to, from } => (b'A', to, from),
        MessageCase::Grant { to, from } => (b'G', to, from),
    };
    let ([to], [from]) = (to.to_le_bytes(), from.to_le_bytes());
    [kind, to, from]
}

/// The message `bytes` hold, or `None` when they hold none.
pub(crate) fn decode(bytes: &[u8]) -> Option<Message> {
    match *bytes {
        [b'A', to, from] => Message::ask(to.into(), from.into()),
        [b'G', to, from] => Message::grant(to.into(), from.into()),
        _ => None,
    }
}

/// The node `message` goes to.
pub(crate) fn addressee(message: Message) -> i32 {
    match message.case() {
        MessageCase::Ask { to, .. } | MessageCase::Grant { to, .. } => to.into(),
    }
}

/// The node `message` comes from.
pub(crate) fn sender(message: Message) -> i32 {
    match message.case() {
        MessageCase::Ask { from, .. } | MessageCase::Grant { from, .. } => from.into(),
    }
}
