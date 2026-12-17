// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The error `ReceiveError`.

use crate::{Busy, FrameError};

/// Why bytes that arrived were dropped. The node is as it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ReceiveError {
    /// The program takes no event now. The caller may offer the bytes again, or lose them.
    Busy,
    /// They are not a message for this node.
    Frame(FrameError),
}

impl From<Busy> for ReceiveError {
    fn from(_: Busy) -> Self {
        Self::Busy
    }
}

impl From<FrameError> for ReceiveError {
    fn from(error: FrameError) -> Self {
        Self::Frame(error)
    }
}
