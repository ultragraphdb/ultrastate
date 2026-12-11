// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A machine's states, by their number.

use crate::Memory;

/// No state.
pub const NO_STATE: u8 = u8::MAX;

/// A machine's states, by their number: `S` of them.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Tables<const S: usize> {
    /// Each state's parent, or [`NO_STATE`].
    pub(crate) parent: [u8; S],
    /// How deep each state lies, a top state at 0.
    pub(crate) level: [u8; S],
    /// The target of each state's initial transition, or [`NO_STATE`].
    pub(crate) initial: [u8; S],
    /// What each state's history remembers.
    pub(crate) memory: [Memory; S],
    /// The default of each state's history, or [`NO_STATE`].
    pub(crate) default: [u8; S],
    /// Each state's row in the graph.
    pub(crate) row: [u16; S],
    /// The row of each state's initial transition, or [`NO_ROW`].
    pub(crate) initial_row: [u16; S],
    /// The row of each state's history, or [`NO_ROW`].
    pub(crate) history_row: [u16; S],
    /// The target of the machine's initial transition.
    pub(crate) top: u8,
}

impl<const S: usize> Tables<S> {
    /// The row of state `state` in the graph.
    #[must_use]
    pub const fn row(&self, state: u8) -> u16 {
        self.row[state as usize]
    }

    /// The row of state `state`'s initial transition, or [`NO_ROW`](crate::NO_ROW).
    #[must_use]
    pub const fn initial_row(&self, state: u8) -> u16 {
        self.initial_row[state as usize]
    }

    /// Whether state `below` is state `above` or lies under it.
    #[must_use]
    pub const fn within(&self, below: u8, above: u8) -> bool {
        let mut at = below;
        while at != NO_STATE {
            if at == above {
                return true;
            }
            at = self.parent[at as usize];
        }
        false
    }

    /// Where the exits of a transition from `source` to `target` stop: the
    /// states from the current leaf up to, not including, this one are
    /// exited, and the states from below it down to the target entered.
    /// A transition to its own source exits and enters it; one to a state
    /// above the source exits up to that state and enters nothing; one to
    /// a state below it does not exit the source.
    #[must_use]
    pub const fn pivot(&self, source: u8, target: u8) -> u8 {
        if source == target {
            return self.parent[source as usize];
        }
        let mut at = source;
        while at != NO_STATE {
            if self.within(target, at) {
                return at;
            }
            at = self.parent[at as usize];
        }
        NO_STATE
    }

    /// The states from below `above` down to `target`, outermost first,
    /// and how many: the states a transition enters.
    #[must_use]
    pub const fn path(&self, above: u8, target: u8) -> ([u8; 16], usize) {
        let mut down = [NO_STATE; 16];
        let mut n = 0;
        let mut at = target;
        while at != above && at != NO_STATE && n < down.len() {
            down[n] = at;
            n += 1;
            at = self.parent[at as usize];
        }
        // Outermost first.
        let mut i = 0;
        while i < n / 2 {
            down.swap(i, n - 1 - i);
            i += 1;
        }
        (down, n)
    }
}
