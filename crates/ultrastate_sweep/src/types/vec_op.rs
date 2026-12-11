// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An operation on a vector used as a reference object.

/// An operation on a [`Vec`] as a [`SequentialSpec`](crate::SequentialSpec).
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum VecOp<T> {
    /// Appends the value.
    Push(T),
    /// Removes and returns the last value.
    Pop,
    /// Returns the length.
    Len,
}
