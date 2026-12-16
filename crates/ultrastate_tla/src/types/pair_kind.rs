// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// Which evaluation of the obligations a pair of node and event comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PairKind {
    /// A pair of an arm's joint check: a node with the fields the arm reads at any value and
    /// every other field at the first value of its domain, and an event of the arm's tag.
    Exact,
    /// A pair of an arm's joint check with every field the arm does not read at another value,
    /// which differs from the first in every part that has two values.
    Refilled,
    /// A pair of an abstracted arm's representatives: the least node, in the joint check's
    /// order, that gives the abstracted calls a tuple of values some node gives, with the fields
    /// the arm reads besides the calls at any value.
    Represented,
    /// A pair of the check of an arm's read set: a random whole node, or its copy with the
    /// fields the arm does not read drawn again, and the event drawn with it.
    Sampled,
}
