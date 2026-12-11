// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A register: the reference object of a read/write register.

mod register_sequential_spec;

/// A register holding one value, the reference object of
/// [`RegisterOp`](crate::RegisterOp)s.
#[derive(Clone, Default, Debug, Hash, PartialEq, Eq)]
pub struct Register<T>(T);

impl<T> Register<T> {
    /// A register holding `value`.
    pub fn new(value: T) -> Self {
        Self(value)
    }

    /// The value held.
    pub fn value(&self) -> &T {
        &self.0
    }
}
