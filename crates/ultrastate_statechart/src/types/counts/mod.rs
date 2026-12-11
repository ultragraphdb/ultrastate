// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a run took of a machine.

use crate::{Graph, Tran, Unhandled};

/// What a run took: how often each row, and what no state handled.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
#[non_exhaustive]
pub struct Counts {
    /// How often each row was taken, by its index in the graph. A row
    /// without a counter ([`Row::counted`](crate::Row::counted)) has 0.
    pub(crate) rows: Vec<u64>,
    /// The unhandled pairs that were met, in model order of the leaf and
    /// then by the signal's index.
    pub(crate) unhandled: Vec<Unhandled>,
}

impl Counts {
    /// The count of each row, by its index.
    #[must_use]
    pub fn rows(&self) -> &[u64] {
        &self.rows
    }

    /// The pairs of a leaf state and a signal that no state handled.
    #[must_use]
    pub fn unhandled(&self) -> &[Unhandled] {
        &self.unhandled
    }

    /// Counts of `rows` by row, and the `unhandled` pairs, which are put
    /// in their order.
    #[must_use]
    pub fn new(rows: Vec<u64>, mut unhandled: Vec<Unhandled>) -> Self {
        unhandled.sort_by_key(|u| u.at);
        Counts { rows, unhandled }
    }

    /// How often the row `tran` names was taken.
    #[must_use]
    pub fn taken(&self, tran: Tran) -> u64 {
        self.rows.get(tran.row() as usize).copied().unwrap_or(0)
    }

    /// The rows of `graph` that have a counter and were never taken, in
    /// model order.
    #[must_use]
    pub fn never<const N: usize>(&self, graph: &Graph<N>) -> Vec<Tran> {
        let rows = graph.rows();
        (0..u16::try_from(rows.len()).unwrap_or(u16::MAX))
            .map(Tran::at)
            .filter(|&t| rows[t.row() as usize].counted() && self.taken(t) == 0)
            .collect()
    }

    /// Add what another run of the same machine took: row by row, and
    /// pair by pair, the pairs kept in their order.
    pub fn add(&mut self, other: &Counts) {
        if self.rows.len() < other.rows.len() {
            self.rows.resize(other.rows.len(), 0);
        }
        for (mine, theirs) in self.rows.iter_mut().zip(&other.rows) {
            *mine += theirs;
        }
        for pair in &other.unhandled {
            match self.unhandled.iter_mut().find(|u| u.at == pair.at) {
                Some(u) => u.count += pair.count,
                None => self.unhandled.push(*pair),
            }
        }
        self.unhandled.sort_by_key(|u| u.at);
    }
}
