// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A write-once register: the reference object of a register written at
//! most once.

mod wo_register_sequential_spec;

/// A register written at most once, the reference object of
/// [`WORegisterOp`](crate::WORegisterOp)s: empty until the first write.
#[derive(Clone, Default, Debug, Hash, PartialEq, Eq)]
pub struct WORegister<T>(Option<T>);

impl<T> WORegister<T> {
    /// A register holding `value`, or empty.
    pub fn new(value: Option<T>) -> Self {
        Self(value)
    }

    /// The value held, if written.
    pub fn value(&self) -> Option<&T> {
        self.0.as_ref()
    }
}
