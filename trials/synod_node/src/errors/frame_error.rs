// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The error `FrameError`.

/// Why bytes that arrived are not a message for this node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FrameError {
    /// They are not as long as a frame.
    Length,
    /// The checksum does not fit the bytes.
    Checksum,
    /// The message belongs to another group.
    Group,
    /// The message is for another node.
    Addressee,
    /// A field, or the kind of message, has a value that the specification does not know.
    Value,
}
