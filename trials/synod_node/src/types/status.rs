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
    /// The program has ended because it can read neither copy of the record, or there is no file. To
    /// start it again does no harm, and helps if only the reading went wrong. To make the store anew
    /// would make the node forget what it promised: if no start helps, the node has to leave the
    /// group.
    Refused,
    /// The program has ended because the disk failed it. The caller starts it again.
    Stopped,
}
