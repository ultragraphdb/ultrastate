// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A linearizability tester recording invocations and returns.

use crate::{ConsistencyTester, LinearizabilityTester, SequentialSpec};
use std::collections::{btree_map, BTreeMap};
use std::fmt::Debug;

impl<T, RefObj> ConsistencyTester<T, RefObj> for LinearizabilityTester<T, RefObj>
where
    T: Copy + Debug + Ord,
    RefObj: Clone + SequentialSpec,
    RefObj::Op: Clone + Debug,
    RefObj::Ret: Clone + Debug + PartialEq,
{
    fn on_invoke(&mut self, thread_id: T, op: RefObj::Op) -> Result<&mut Self, String> {
        if !self.is_valid_history {
            return Err("Earlier history was invalid.".to_owned());
        }
        let in_flight = self.in_flight_by_thread.entry(thread_id);
        if let btree_map::Entry::Occupied(occupied) = in_flight {
            self.is_valid_history = false;
            let (_, in_flight_op) = occupied.get();
            return Err(format!(
                "Thread already has an operation in flight. thread_id={:?}, op={:?}, history_by_thread={:?}",
                thread_id, in_flight_op, self.history_by_thread
            ));
        }
        let last_completed = self
            .history_by_thread
            .iter()
            .filter(|(id, completed)| **id != thread_id && !completed.is_empty())
            .map(|(id, completed)| (*id, completed.len() - 1))
            .collect::<BTreeMap<_, _>>();
        let _: &mut _ = in_flight.or_insert((last_completed, op));
        // The search walks the threads of `history_by_thread`.
        let _: &mut _ = self.history_by_thread.entry(thread_id).or_default();
        Ok(self)
    }

    fn on_return(&mut self, thread_id: T, ret: RefObj::Ret) -> Result<&mut Self, String> {
        if !self.is_valid_history {
            return Err("Earlier history was invalid.".to_owned());
        }
        let Some((completed, op)) = self.in_flight_by_thread.remove(&thread_id) else {
            self.is_valid_history = false;
            return Err(format!(
                "There is no in-flight invocation for this thread ID. \
                 thread_id={:?}, unexpected_return={:?}, history={:?}",
                thread_id,
                ret,
                self.history_by_thread.entry(thread_id).or_default()
            ));
        };
        self.history_by_thread
            .entry(thread_id)
            .or_default()
            .push_back((completed, op, ret));
        Ok(self)
    }

    fn is_consistent(&self) -> bool {
        self.serialized_history().is_some()
    }
}
