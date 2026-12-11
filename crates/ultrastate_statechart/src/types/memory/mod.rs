// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a state's history remembers.

/// What a state's history remembers.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Memory {
    /// The state declares no history.
    None,
    /// The direct substate last entered.
    Shallow,
    /// The leaf last entered.
    Deep,
}
