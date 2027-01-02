// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Types for the generated core.

/// Narrowest signed integer covering all domain values.
pub type Int = i8;

/// Narrows an intermediate `i64` value into [`Int`].
#[inline]
pub(crate) fn narrow(x: i64) -> Int {
let converted = Int::try_from(x);
debug_assert!(converted.is_ok(), "value outside Int domain");
converted.unwrap_or(0)
}

/// Record `Node`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Node {
    pub(crate) me: Int,
    pub(crate) count: Int,
    pub(crate) heard: Int,
}

impl Node {
    /// Canonical filler value.
    pub const FILL: Self = Self {
        me: 0,
        count: 0,
        heard: 0,
    };

    /// Checked constructor enforcing all field domains.
#[must_use]
pub fn try_new(me: Int, count: Int, heard: Int) -> Option<Self> {
        if !((0..=1).contains(&me)) { return None; }
        if !((0..=2).contains(&count)) { return None; }
        if !((0..=1).contains(&heard) || heard == -1) { return None; }
        Some(Self { me, count, heard })
    }

    /// Field `me`.
#[must_use]
pub const fn me(&self) -> Int { self.me }

    /// Field `count`.
#[must_use]
pub const fn count(&self) -> Int { self.count }

    /// Field `heard`.
#[must_use]
pub const fn heard(&self) -> Int { self.heard }

}

/// Variant enum backing [`Message`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MessageCase {
    /// Variant `Full`.
    Full {
        /// Field `to`.
        to: Int,
        /// Field `from`.
        from: Int,
    },
}

/// Payload inductive `Message`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Message(pub(crate) MessageCase);

impl Message {
/// Returns the inner variant.
#[must_use]
pub const fn case(&self) -> MessageCase { self.0 }

    /// Canonical filler value.
    pub const FILL: Self = Self(MessageCase::Full { to: 0, from: 0 });

    /// Checked constructor for `Full`.
#[must_use]
pub fn full(to: Int, from: Int) -> Option<Self> {
        if !((0..=1).contains(&to)) { return None; }
        if !((0..=1).contains(&from)) { return None; }
        Some(Self(MessageCase::Full { to, from }))
    }

}

/// Variant enum backing [`Event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventCase {
    /// Variant `Tick`.
    Tick,
    /// Variant `Tell`.
    Tell {
        /// Field `server`.
        server: Int,
    },
    /// Variant `EvFull`.
    EvFull {
        /// Field `to`.
        to: Int,
        /// Field `from`.
        from: Int,
    },
}

/// Payload inductive `Event`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Event(pub(crate) EventCase);

impl Event {
/// Returns the inner variant.
#[must_use]
pub const fn case(&self) -> EventCase { self.0 }

    /// Canonical filler value.
    pub const FILL: Self = Self(EventCase::Tick);

    /// Constructs `Tick`.
#[must_use]
pub const fn tick() -> Self { Self(EventCase::Tick) }

    /// Checked constructor for `Tell`.
#[must_use]
pub fn tell(server: Int) -> Option<Self> {
        if !((0..=1).contains(&server)) { return None; }
        Some(Self(EventCase::Tell { server }))
    }

    /// Checked constructor for `EvFull`.
#[must_use]
pub fn ev_full(to: Int, from: Int) -> Option<Self> {
        if !((0..=1).contains(&to)) { return None; }
        if !((0..=1).contains(&from)) { return None; }
        Some(Self(EventCase::EvFull { to, from }))
    }

    /// Converts an arriving `Message` into its `Event`.
#[must_use]
pub const fn of_message(m: Message) -> Self {
match m.case() {
            MessageCase::Full { to, from } => Self(EventCase::EvFull { to, from }),
        }
    }

}

/// Output of one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeOut {
pub(crate) node: Node,
pub(crate) out: Option<Message>,
}

impl NodeOut {
/// Next node state.
#[must_use]
pub const fn node(&self) -> Node { self.node }

/// Optional output item.
#[must_use]
pub const fn out(&self) -> Option<Message> { self.out }
}
