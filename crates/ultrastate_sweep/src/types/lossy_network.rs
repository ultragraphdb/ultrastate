// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Whether a network may lose messages.

/// Whether an [`ActorModel`](crate::ActorModel)'s network may lose
/// messages: if so, dropping each message in flight is an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LossyNetwork {
    /// Messages may be lost.
    Yes,
    /// No message is lost.
    No,
}
