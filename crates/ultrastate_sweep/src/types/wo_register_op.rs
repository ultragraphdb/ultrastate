// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An operation on a write-once register.

/// An operation on a [`WORegister`](crate::WORegister).
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum WORegisterOp<T> {
    /// Sets the value if the register is empty.
    Write(T),
    /// Returns the value, if any.
    Read,
}
