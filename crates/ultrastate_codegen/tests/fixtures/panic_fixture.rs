// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The panic check's fixture: an array indexed by a plain integer, which Rust checks against
//! its bound and panics past it.
#![no_std]

/// `a[i]`, with the bound check that calls `panic_bounds_check`.
#[must_use]
pub fn get(a: &[u8; 4], i: usize) -> u8 {
    a[i]
}
