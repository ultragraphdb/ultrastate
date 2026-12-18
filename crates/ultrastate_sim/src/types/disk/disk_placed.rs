// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! Faults placed on operations by their number.

use super::placed_entry::PlacedEntry;
use super::Disk;
use crate::{DiskError, PlacedFault};

impl Disk {
    /// Place `fault` on operation `op`, counted from 1 by the caller,
    /// whatever the rates are. A fault placed again on the same operation
    /// replaces the first.
    ///
    /// # Panics
    ///
    /// If `op` is 0, or if [`DiskConfig::placed_faults`](crate::DiskConfig::placed_faults)
    /// faults wait to strike already.
    pub fn place(&mut self, op: u64, fault: PlacedFault) {
        assert!(op > 0, "operations are numbered from 1");
        let placed = &mut self.placed[..self.placed_len];
        if let Some(existing) = placed.iter_mut().find(|e| !e.used && e.op == op) {
            existing.fault = fault;
            return;
        }
        let entry = PlacedEntry {
            op,
            fault,
            used: false,
        };
        if let Some(reuse) = placed.iter_mut().find(|e| e.used) {
            *reuse = entry;
            return;
        }
        assert!(
            self.placed_len < self.placed.len(),
            "no room to place another fault"
        );
        self.placed[self.placed_len] = entry;
        self.placed_len += 1;
    }

    /// The fault placed on operation `op`, which strikes now and never
    /// again; none for operation 0.
    pub(super) fn take_placed(&mut self, op: u64) -> Option<PlacedFault> {
        if op == 0 {
            return None;
        }
        let mut found = None;
        for entry in &mut self.placed[..self.placed_len] {
            if !entry.used && entry.op == op {
                entry.used = true;
                found = Some(entry.fault);
            }
        }
        found
    }

    /// `f`, an operation on names, under the fault `placed`: `FailAfter`
    /// does it and fails, any other fails before it.
    pub(super) fn under_placed<T>(
        &mut self,
        placed: Option<PlacedFault>,
        f: impl FnOnce(&mut Self) -> Result<T, DiskError>,
    ) -> Result<T, DiskError> {
        match placed {
            Some(PlacedFault::FailAfter) => {
                let _done = f(self);
                self.counters.placed_fail_after.one();
                Err(DiskError::Io)
            }
            Some(_) => {
                self.counters.placed_fail.one();
                Err(DiskError::Io)
            }
            None => f(self),
        }
    }
}
