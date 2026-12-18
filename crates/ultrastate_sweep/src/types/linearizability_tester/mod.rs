// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A tester of a concurrent history's linearizability.
//!
//! The tester's API follows stateright's `LinearizabilityTester`
//! (<https://github.com/stateright/stateright>); this implementation is UltraState's own.

mod linearizability_tester_record;
mod linearizability_tester_search;

use crate::types::call::Call;
use crate::SequentialSpec;
use std::collections::BTreeMap;

/// Records a concurrent history and tells whether it is
/// [linearizable](https://en.wikipedia.org/wiki/Linearizability) with respect to a
/// [`SequentialSpec`]: whether some order of its operations, one at a time on the
/// specification, gives every completed operation its return and keeps real time, so that an
/// operation that returned before another was invoked comes first. An operation still in flight
/// takes effect with the return the specification gives, or not at all.
///
/// Each invocation and each return is stamped with the next tick of one clock, so real time is
/// the order in which they were recorded.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LinearizabilityTester<T, RefObj: SequentialSpec> {
    /// The specification in its initial state.
    reference: RefObj,
    /// The operations, in the order invoked.
    calls: Vec<Call<T, RefObj::Op, RefObj::Ret>>,
    /// For each thread with an operation in flight, its index in `calls`.
    in_flight: BTreeMap<T, usize>,
    /// The next tick.
    clock: usize,
    /// False once a thread invoked twice without a return, or returned without an invocation.
    valid: bool,
}

impl<T: Ord, RefObj: SequentialSpec> LinearizabilityTester<T, RefObj> {
    /// A tester of an empty history on `init_ref_obj`, the specification in its initial state.
    pub fn new(init_ref_obj: RefObj) -> Self {
        Self {
            reference: init_ref_obj,
            calls: Vec::new(),
            in_flight: BTreeMap::new(),
            clock: 0,
            valid: true,
        }
    }

    /// The operations recorded, in flight or returned.
    pub fn len(&self) -> usize {
        self.calls.len()
    }

    /// Whether no operation is recorded.
    pub fn is_empty(&self) -> bool {
        self.calls.is_empty()
    }
}

impl<T: Ord, RefObj: Default + SequentialSpec> Default for LinearizabilityTester<T, RefObj> {
    /// A tester of an empty history on the specification's default.
    fn default() -> Self {
        Self::new(RefObj::default())
    }
}
