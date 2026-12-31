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

/// Record `Grant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Grant {
    pub(crate) client: Int,
    pub(crate) until: Int,
}

impl Grant {
    /// Canonical filler value.
    pub const FILL: Self = Self {
        client: 0,
        until: 0,
    };

    /// Checked constructor enforcing all field domains.
#[must_use]
pub fn try_new(client: Int, until: Int) -> Option<Self> {
        if !((0..=1).contains(&client)) { return None; }
        if !((0..=110).contains(&until)) { return None; }
        Some(Self { client, until })
    }

    /// Field `client`.
#[must_use]
pub const fn client(&self) -> Int { self.client }

    /// Field `until`.
#[must_use]
pub const fn until(&self) -> Int { self.until }

}

/// Record `Node`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Node {
    pub(crate) now: Int,
    pub(crate) holder: Int,
    pub(crate) deadline: Int,
}

impl Node {
    /// Canonical filler value.
    pub const FILL: Self = Self {
        now: 0,
        holder: 0,
        deadline: 0,
    };

    /// Checked constructor enforcing all field domains.
#[must_use]
pub fn try_new(now: Int, holder: Int, deadline: Int) -> Option<Self> {
        if !((0..=100).contains(&now)) { return None; }
        if !((0..=1).contains(&holder) || holder == -1) { return None; }
        if !((0..=110).contains(&deadline)) { return None; }
        Some(Self { now, holder, deadline })
    }

    /// Field `now`.
#[must_use]
pub const fn now(&self) -> Int { self.now }

    /// Field `holder`.
#[must_use]
pub const fn holder(&self) -> Int { self.holder }

    /// Field `deadline`.
#[must_use]
pub const fn deadline(&self) -> Int { self.deadline }

}

/// Variant enum backing [`Event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventCase {
    /// Variant `Tick`.
    Tick {
        /// Field `time`.
        time: Int,
    },
    /// Variant `Acquire`.
    Acquire {
        /// Field `client`.
        client: Int,
    },
    /// Variant `Release`.
    Release {
        /// Field `client`.
        client: Int,
    },
}

/// Payload inductive `Event`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Event(pub(crate) EventCase);

impl Event {
/// Returns the inner variant.
#[must_use]
pub const fn case(&self) -> EventCase { self.0 }

    /// Canonical filler value.
    pub const FILL: Self = Self(EventCase::Tick { time: 0 });

    /// Checked constructor for `Tick`.
#[must_use]
pub fn tick(time: Int) -> Option<Self> {
        if !((0..=100).contains(&time)) { return None; }
        Some(Self(EventCase::Tick { time }))
    }

    /// Checked constructor for `Acquire`.
#[must_use]
pub fn acquire(client: Int) -> Option<Self> {
        if !((0..=1).contains(&client)) { return None; }
        Some(Self(EventCase::Acquire { client }))
    }

    /// Checked constructor for `Release`.
#[must_use]
pub fn release(client: Int) -> Option<Self> {
        if !((0..=1).contains(&client)) { return None; }
        Some(Self(EventCase::Release { client }))
    }

}

/// Output of one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeOut {
pub(crate) node: Node,
pub(crate) out: Option<Grant>,
}

impl NodeOut {
/// Next node state.
#[must_use]
pub const fn node(&self) -> Node { self.node }

/// Optional output item.
#[must_use]
pub const fn out(&self) -> Option<Grant> { self.out }
}
