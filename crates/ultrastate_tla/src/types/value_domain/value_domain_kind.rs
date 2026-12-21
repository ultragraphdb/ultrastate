// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_value::Symbol;

use super::ValueDomain;
use crate::IntSet;

/// How a [`ValueDomain`] builds its values.
pub(super) enum Kind {
    /// Booleans or strings, listed.
    List(Vec<Value>),
    /// Integers, each an `i32`.
    Ints(IntSet),
    /// The subsets of the listed elements, as bit patterns of the index.
    Subset(Vec<Value>),
    /// The functions from the listed keys into a range, as digits of the index.
    Function {
        keys: Vec<Value>,
        range: Box<ValueDomain>,
    },
    /// Tuples, one part per component.
    Tuple(Vec<ValueDomain>),
    /// Records, with the sentinel record first if the type declares one.
    Record(Vec<Symbol>, Vec<ValueDomain>, Option<Value>),
    /// Tagged records, variant by variant, each a record whose names include `tag`.
    Union(Vec<ValueDomain>),
    /// Sequences of the element domain, shortest first, each length's as digits of the index.
    Seq {
        element: Box<ValueDomain>,
        capacity: usize,
    },
}
