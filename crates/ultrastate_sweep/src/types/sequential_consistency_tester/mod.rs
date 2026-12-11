// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A tester of a concurrent history's sequential consistency.

mod sequential_consistency_tester_consistency;
mod sequential_consistency_tester_serialize;

use crate::SequentialSpec;
use std::collections::{BTreeMap, VecDeque};

/// The completed operations of each thread, with their returns, in order.
type HistoryByThread<T, Op, Ret> = BTreeMap<T, VecDeque<(Op, Ret)>>;

/// Records a concurrent history of operations and tests whether it is
/// [sequentially consistent](https://en.wikipedia.org/wiki/Sequential_consistency)
/// with respect to a [`SequentialSpec`]: whether some interleaving of the
/// threads' operations, each thread's in its own order, is valid for the
/// spec. Unlike [`LinearizabilityTester`](crate::LinearizabilityTester),
/// it does not keep real-time order across threads.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SequentialConsistencyTester<T, RefObj: SequentialSpec> {
    init_ref_obj: RefObj,
    history_by_thread: HistoryByThread<T, RefObj::Op, RefObj::Ret>,
    in_flight_by_thread: BTreeMap<T, RefObj::Op>,
    is_valid_history: bool,
}

impl<T: Ord, RefObj: SequentialSpec> SequentialConsistencyTester<T, RefObj> {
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

impl<T: Ord, RefObj: Default + SequentialSpec> Default for SequentialConsistencyTester<T, RefObj> {
    fn default() -> Self {
        Self::new(RefObj::default())
    }
}
