// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A graph's run-time tables.

use crate::{Graph, Kind, Memory, Tables, NO_ROW, NO_STATE};

impl<const N: usize> Graph<N> {
    /// How many states the graph has.
    #[must_use]
    pub const fn states(&self) -> usize {
        let rows = self.rows();
        let mut count = 0;
        let mut i = 0;
        while i < rows.len() {
            if matches!(rows[i].kind, Kind::State) {
                count += 1;
            }
            i += 1;
        }
        count
    }

    /// The tables of a checked graph of `S` states.
    #[must_use]
    pub const fn tables<const S: usize>(&self) -> Tables<S> {
        let rows = self.rows();
        let mut t = Tables {
            parent: [NO_STATE; S],
            level: [0; S],
            initial: [NO_STATE; S],
            memory: [Memory::None; S],
            default: [NO_STATE; S],
            row: [NO_ROW; S],
            initial_row: [NO_ROW; S],
            history_row: [NO_ROW; S],
            top: NO_STATE,
        };
        let mut i = 0;
        while i < rows.len() {
            let row = &rows[i];
            let s = row.ordinal as usize;
            let to = if row.to == NO_ROW {
                NO_STATE
            } else {
                rows[row.to as usize].ordinal
            };
            match row.kind {
                Kind::State if s < S => {
                    t.row[s] = i as u16;
                    t.level[s] = row.level;
                    if row.up != NO_ROW {
                        t.parent[s] = rows[row.up as usize].ordinal;
                    }
                }
                Kind::Initial if row.owner == NO_ROW => t.top = to,
                Kind::Initial if s < S => {
                    t.initial[s] = to;
                    t.initial_row[s] = i as u16;
                }
                Kind::History if s < S => {
                    t.memory[s] = row.memory;
                    t.default[s] = to;
                    t.history_row[s] = i as u16;
                }
                Kind::State
                | Kind::Entry
                | Kind::Exit
                | Kind::Initial
                | Kind::History
                | Kind::Transition
                | Kind::Choice
                | Kind::Branch => {}
            }
            i += 1;
        }
        t
    }
}
