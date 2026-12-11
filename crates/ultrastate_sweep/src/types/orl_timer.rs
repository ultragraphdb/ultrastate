// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A timer of an ordered reliable link.

/// A timer of an [`OrlActor`](crate::OrlActor): the link's resend timer,
/// or a timer of the wrapped actor.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum OrlTimer<Timer> {
    /// Resends the messages not acknowledged.
    Network,
    /// The wrapped actor's timer.
    User(Timer),
}
