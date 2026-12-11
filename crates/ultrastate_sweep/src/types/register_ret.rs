// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! What an operation on a register returns.

/// What a [`RegisterOp`](crate::RegisterOp) returns.
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegisterRet<T> {
    /// A write completed.
    WriteOk,
    /// A read returned this value.
    ReadOk(T),
}
