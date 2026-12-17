// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The node a message is for.

use paxos_single::{Message, MessageCase};

/// The node `message` is for: its field `to`.
#[must_use]
pub fn addressee(message: Message) -> i32 {
    match message.case() {
        MessageCase::NextBallot { to, .. }
        | MessageCase::LastVote { to, .. }
        | MessageCase::BeginBallot { to, .. }
        | MessageCase::Voted { to, .. }
        | MessageCase::Success { to, .. } => i32::from(to),
    }
}
