// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A deliberate path to a panic, which the release-object check of
//! `scripts/test-lean.sh` must find: an array indexed by a domain printed as
//! a plain integer rather than as its enum. `Slot` holds 0 to 3 only, but the
//! optimizer cannot see that, so `read` keeps its bounds check and calls
//! `core::panicking::panic_bounds_check`.

/// The integers from 0 to 3, as a plain `u8`.
#[derive(Clone, Copy, Debug)]
pub struct Slot(u8);

impl Slot {
    /// `Some` slot `v` when `v` is at most 3.
    pub fn new(v: u8) -> Option<Self> {
        (v < 4).then_some(Self(v))
    }
}

/// The cell at `slot`.
pub fn read(cells: &[u32; 4], slot: Slot) -> u32 {
    cells[usize::from(slot.0)]
}
