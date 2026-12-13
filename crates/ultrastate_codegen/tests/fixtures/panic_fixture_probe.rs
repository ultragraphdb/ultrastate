// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The probe of the panic check's fixture: it calls `get`, which `rustc` emits only where a
//! caller inlines it.
#![no_std]

/// `get`, kept out of line.
#[inline(never)]
#[must_use]
pub fn probe(a: &[u8; 4], i: usize) -> u8 {
    panic_fixture::get(a, i)
}
