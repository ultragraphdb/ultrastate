// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! How strongly a fairness class constrains the loops of a behavior.

/// How a [`Fairness`](crate::Fairness) class constrains a behavior that
/// ends in a loop, or in a terminal state that it repeats for ever.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Strength {
    /// A loop that enables the class in each of its states takes one of
    /// its actions.
    Weak,
    /// A loop that enables the class in any of its states takes one of its
    /// actions.
    Strong,
}
