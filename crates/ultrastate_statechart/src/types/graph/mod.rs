// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A machine's rows, and the builder that makes them.

mod graph_check;
mod graph_default;
mod graph_find;
mod graph_rules;
mod graph_tables;

use crate::{Kind, Memory, Outcome, Row};

/// The most states of a machine, and the deepest a state may lie.
pub const STATES_MOST: usize = 255;

/// The deepest a state may lie below a top state.
pub const LEVELS_MOST: u8 = 15;

/// A machine's rows, in model order: `N` of them.
#[derive(Clone, Copy, Debug)]
pub struct Graph<const N: usize> {
    pub(crate) rows: [Row; N],
    pub(crate) len: usize,
}

impl<const N: usize> Graph<N> {
    /// A graph with no row yet.
    #[must_use]
    pub const fn new() -> Self {
        Graph {
            rows: [Row::EMPTY; N],
            len: 0,
        }
    }

    const fn push(mut self, row: Row) -> Self {
        if self.len < N {
            self.rows[self.len] = row;
        }
        self.len += 1;
        self
    }

    /// The machine's initial transition: the first row.
    #[must_use]
    pub const fn top(self, target: &'static str, action: &'static str) -> Self {
        self.push(Row {
            kind: Kind::Initial,
            outcome: Outcome::Target,
            target,
            action,
            ..Row::EMPTY
        })
    }

    /// A state, with its parent's name or none.
    #[must_use]
    pub const fn place(self, name: &'static str, parent: &'static str) -> Self {
        self.push(Row {
            kind: Kind::State,
            name,
            parent,
            ..Row::EMPTY
        })
    }

    /// The entry or exit action of the state declared last.
    #[must_use]
    pub const fn edge(self, kind: Kind, action: &'static str) -> Self {
        self.push(Row {
            kind,
            action,
            ..Row::EMPTY
        })
    }

    /// The initial transition of the state declared last.
    #[must_use]
    pub const fn begin(self, target: &'static str, action: &'static str) -> Self {
        self.push(Row {
            kind: Kind::Initial,
            outcome: Outcome::Target,
            target,
            action,
            ..Row::EMPTY
        })
    }

    /// The history of the state declared last, with its default.
    #[must_use]
    pub const fn recall(self, memory: Memory, target: &'static str) -> Self {
        self.push(Row {
            kind: Kind::History,
            outcome: Outcome::Target,
            memory,
            target,
            ..Row::EMPTY
        })
    }

    /// What the state declared last does on `triggers`: an outcome of its
    /// own, or, with [`Outcome::Choice`], the branches that follow.
    #[must_use]
    pub const fn on(
        self,
        triggers: &'static [&'static str],
        outcome: Outcome,
        target: &'static str,
        action: &'static str,
    ) -> Self {
        let kind = match outcome {
            Outcome::Choice => Kind::Choice,
            Outcome::None
            | Outcome::Target
            | Outcome::History
            | Outcome::Internal
            | Outcome::Pass => Kind::Transition,
        };
        let name = if triggers.is_empty() { "" } else { triggers[0] };
        self.push(Row {
            kind,
            name,
            triggers,
            outcome,
            target,
            action,
            ..Row::EMPTY
        })
    }

    /// A branch at nesting `depth` of the choice above it: its guard,
    /// `else` for the last, and its outcome.
    #[must_use]
    pub const fn branch(
        self,
        guard: &'static str,
        outcome: Outcome,
        target: &'static str,
        action: &'static str,
        depth: u8,
    ) -> Self {
        let kind = match outcome {
            Outcome::Choice => Kind::Choice,
            Outcome::None
            | Outcome::Target
            | Outcome::History
            | Outcome::Internal
            | Outcome::Pass => Kind::Branch,
        };
        self.push(Row {
            kind,
            name: guard,
            outcome,
            target,
            action,
            depth,
            ..Row::EMPTY
        })
    }

    /// The rows.
    #[must_use]
    pub const fn rows(&self) -> &[Row] {
        let (rows, _) = self.rows.split_at(if self.len < N { self.len } else { N });
        rows
    }
}
