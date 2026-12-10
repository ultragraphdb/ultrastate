// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One row of a machine.

use crate::{Kind, Memory, Outcome};

/// No row, and no state.
pub const NO_ROW: u16 = u16::MAX;

/// One row of a machine.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct Row {
    /// What the row is.
    pub(crate) kind: Kind,
    /// A state's name; a transition's or a choice's first trigger; a
    /// branch's guard, `else` for the last.
    pub(crate) name: &'static str,
    /// The triggers of a transition or of a choice on a signal.
    pub(crate) triggers: &'static [&'static str],
    /// What it leads to.
    pub(crate) outcome: Outcome,
    /// The target state's name, or empty.
    pub(crate) target: &'static str,
    /// A state's parent's name, or empty.
    pub(crate) parent: &'static str,
    /// The action's name, or empty.
    pub(crate) action: &'static str,
    /// 0 for a state's own items; a branch's nesting, from 1.
    pub(crate) depth: u8,
    /// A history row's kind.
    pub(crate) memory: Memory,
    /// The row of the state the row belongs to; [`NO_ROW`] for the
    /// machine's initial transition. A state's own row for a state.
    pub(crate) owner: u16,
    /// The row of the target state, or [`NO_ROW`].
    pub(crate) to: u16,
    /// For a state: its parent's row, or [`NO_ROW`].
    pub(crate) up: u16,
    /// For a state: its number among the states, in order; for any other
    /// row, its owner's.
    pub(crate) ordinal: u8,
    /// For a state: how deep it lies, a top state at 0.
    pub(crate) level: u8,
}

impl Row {
    /// What the row is.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// A state's name; a transition's or a choice's first trigger; a branch's
    /// guard, `else` for the last.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The triggers of a transition or of a choice on a signal.
    #[must_use]
    pub const fn triggers(&self) -> &'static [&'static str] {
        self.triggers
    }

    /// What the row leads to.
    #[must_use]
    pub const fn outcome(&self) -> Outcome {
        self.outcome
    }

    /// The target state's name, or empty.
    #[must_use]
    pub const fn target(&self) -> &'static str {
        self.target
    }

    /// A state's parent's name, or empty.
    #[must_use]
    pub const fn parent(&self) -> &'static str {
        self.parent
    }

    /// The action's name, or empty.
    #[must_use]
    pub const fn action(&self) -> &'static str {
        self.action
    }

    /// 0 for a state's own items; a branch's nesting, from 1.
    #[must_use]
    pub const fn depth(&self) -> u8 {
        self.depth
    }

    /// A history row's kind.
    #[must_use]
    pub const fn memory(&self) -> Memory {
        self.memory
    }

    /// The row of the state the row belongs to; [`NO_ROW`] for the machine's
    /// initial transition; its own row for a state.
    #[must_use]
    pub const fn owner(&self) -> u16 {
        self.owner
    }

    /// The row of the target state, or [`NO_ROW`].
    #[must_use]
    pub const fn to(&self) -> u16 {
        self.to
    }

    /// For a state, its parent's row, or [`NO_ROW`].
    #[must_use]
    pub const fn up(&self) -> u16 {
        self.up
    }

    /// For a state, its number among the states; for any other row, its
    /// owner's.
    #[must_use]
    pub const fn ordinal(&self) -> u8 {
        self.ordinal
    }

    /// For a state, how deep it lies, a top state at 0.
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.level
    }

    /// Whether the row has a counter: a state, an initial
    /// transition, a history, and every outcome that ends an event or
    /// leaves it to the parent. An entry, an exit and a choice have none.
    #[must_use]
    pub const fn counted(&self) -> bool {
        match self.kind {
            Kind::State | Kind::Initial | Kind::History | Kind::Transition | Kind::Branch => true,
            Kind::Entry | Kind::Exit | Kind::Choice => false,
        }
    }

    pub(crate) const EMPTY: Row = Row {
        kind: Kind::State,
        name: "",
        triggers: &[],
        outcome: Outcome::None,
        target: "",
        parent: "",
        action: "",
        depth: 0,
        memory: Memory::None,
        owner: NO_ROW,
        to: NO_ROW,
        up: NO_ROW,
        ordinal: 0,
        level: 0,
    };
}
