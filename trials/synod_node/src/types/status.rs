// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `Status`.

/// What the program is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(clippy::exhaustive_enums, reason = "the caller has to act on each")]
pub enum Status {
    /// A disk operation is under way, and the program takes no event.
    Working,
    /// The program waits for an event.
    Ready,
    /// The store is made, and the program has ended. From now on the node is only ever started.
    Made,
    /// The program has ended because there is no record, or it is not this node's. To make it anew
    /// would make the node forget what it promised: the node has to leave the group.
    Refused,
    /// The program has ended because the disk failed it. The caller starts it again.
    Stopped,
}
