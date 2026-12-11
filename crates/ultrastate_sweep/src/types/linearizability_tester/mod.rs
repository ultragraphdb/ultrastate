// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A tester of a concurrent history's linearizability.

mod linearizability_tester_consistency;
mod linearizability_tester_serialize;

use crate::SequentialSpec;
use std::collections::{BTreeMap, VecDeque};

/// For each other thread, the index of the last operation it completed.
type LastCompleted<T> = BTreeMap<T, usize>;
/// A completed operation: what other threads had completed when it was
/// invoked, the operation, and its return.
type Complete<T, Op, Ret> = (LastCompleted<T>, Op, Ret);
/// An operation in flight: what other threads had completed when it was
/// invoked, and the operation.
type InFlight<T, Op> = (LastCompleted<T>, Op);
/// The completed operations of each thread, in order.
type HistoryByThread<T, Op, Ret> = BTreeMap<T, VecDeque<Complete<T, Op, Ret>>>;

/// Records a concurrent history of operations and tests whether it is
/// [linearizable](https://en.wikipedia.org/wiki/Linearizability) with
/// respect to a [`SequentialSpec`]: whether some total order of the
/// operations is valid for the spec and keeps each operation after every
/// operation that completed before it was invoked, on any thread.
///
/// When invoked, an operation records the index of the last operation each
/// other thread completed; a total order that places it before one of those
/// breaks real-time order and is rejected.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct LinearizabilityTester<T, RefObj: SequentialSpec> {
    init_ref_obj: RefObj,
    history_by_thread: HistoryByThread<T, RefObj::Op, RefObj::Ret>,
    in_flight_by_thread: BTreeMap<T, InFlight<T, RefObj::Op>>,
    is_valid_history: bool,
}

impl<T: Ord, RefObj: SequentialSpec> LinearizabilityTester<T, RefObj> {
    /// A tester of an empty history against `init_ref_obj`.
    pub fn new(init_ref_obj: RefObj) -> Self {
        Self {
            init_ref_obj,
            history_by_thread: BTreeMap::new(),
            in_flight_by_thread: BTreeMap::new(),
            is_valid_history: true,
        }
    }

    /// The number of operations recorded, in flight or completed.
    pub fn len(&self) -> usize {
        self.in_flight_by_thread.len()
            + self
                .history_by_thread
                .values()
                .map(VecDeque::len)
                .sum::<usize>()
    }

    /// Whether no operation is recorded.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T: Ord, RefObj: Default + SequentialSpec> Default for LinearizabilityTester<T, RefObj> {
    fn default() -> Self {
        Self::new(RefObj::default())
    }
}
