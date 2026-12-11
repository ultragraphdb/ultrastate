// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! What an operation on a write-once register returns.

/// What a [`WORegisterOp`](crate::WORegisterOp) returns.
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum WORegisterRet<T> {
    /// The write set the value, or found the same value set.
    WriteOk,
    /// The write found another value set.
    WriteFail,
    /// A read returned this value, or `None` if the register is empty.
    ReadOk(Option<T>),
}
