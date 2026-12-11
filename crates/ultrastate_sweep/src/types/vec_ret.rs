// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! What an operation on a vector returns.

/// What a [`VecOp`](crate::VecOp) returns.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum VecRet<T> {
    /// A push completed.
    PushOk,
    /// A pop returned this value, or `None` if the vector was empty.
    PopOk(Option<T>),
    /// The length.
    LenOk(usize),
}
