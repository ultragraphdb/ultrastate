// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The search for a total order of a history that is valid for the spec
//! and keeps real-time order.

use super::{Complete, InFlight, LastCompleted};
use crate::{LinearizabilityTester, SequentialSpec};
use std::borrow::Cow;
use std::collections::{BTreeMap, VecDeque};
use std::fmt::Debug;

/// The completed operations of each thread not yet placed in the total
/// order, each with its index in its thread's history.
type Remaining<T, Op, Ret> = BTreeMap<T, VecDeque<(usize, Complete<T, Op, Ret>)>>;

impl<T, RefObj> LinearizabilityTester<T, RefObj>
where
    T: Copy + Debug + Ord,
    RefObj: Clone + SequentialSpec,
    RefObj::Op: Clone + Debug,
    RefObj::Ret: Clone + Debug + PartialEq,
{
    /// A total order of the history that the spec accepts and that keeps
    /// real-time order, with a return for each operation still in flight;
    /// `None` if there is none or the history is invalid.
    pub fn serialized_history(&self) -> Option<Vec<(RefObj::Op, RefObj::Ret)>> {
        if !self.is_valid_history {
            return None;
        }
        let remaining = self
            .history_by_thread
            .iter()
            .map(|(thread, completed)| (*thread, completed.iter().cloned().enumerate().collect()))
            .collect();
        Self::serialize(
            &[],
            &self.init_ref_obj,
            &remaining,
            &self.in_flight_by_thread,
        )
    }

    /// Extends `valid_history` by each thread's next operation in turn,
    /// depth first, until every completed operation is placed.
    fn serialize(
        valid_history: &[(RefObj::Op, RefObj::Ret)],
        ref_obj: &RefObj,
        remaining: &Remaining<T, RefObj::Op, RefObj::Ret>,
        in_flight: &BTreeMap<T, InFlight<T, RefObj::Op>>,
    ) -> Option<Vec<(RefObj::Op, RefObj::Ret)>> {
        if remaining.values().all(VecDeque::is_empty) {
            return Some(valid_history.to_vec());
        }
        for (thread_id, history) in remaining {
            let mut remaining = Cow::Borrowed(remaining);
            let mut in_flight = Cow::Borrowed(in_flight);
            let mut ref_obj = Cow::Borrowed(ref_obj);
            let step = if history.is_empty() {
                // An operation in flight may take effect, with any return.
                if !in_flight.contains_key(thread_id) {
                    continue;
                }
                let Some((completed, op)) = in_flight.to_mut().remove(thread_id) else {
                    continue;
                };
                if breaks_real_time(&completed, &remaining) {
                    continue;
                }
                let ret = ref_obj.to_mut().invoke(&op);
                (op, ret)
            } else {
                let next = remaining
                    .to_mut()
                    .get_mut(thread_id)
                    .and_then(VecDeque::pop_front);
                let Some((_, (completed, op, ret))) = next else {
                    continue;
                };
                if breaks_real_time(&completed, &remaining)
                    || !ref_obj.to_mut().is_valid_step(&op, &ret)
                {
                    continue;
                }
                (op, ret)
            };
            let mut extended = valid_history.to_vec();
            extended.push(step);
            if let Some(found) = Self::serialize(&extended, &ref_obj, &remaining, &in_flight) {
                return Some(found);
            }
        }
        None
    }
}

/// Whether placing an operation now breaks real-time order: a peer has not
/// yet placed an operation it had completed when this one was invoked.
fn breaks_real_time<T: Ord, Op, Ret>(
    completed: &LastCompleted<T>,
    remaining: &Remaining<T, Op, Ret>,
) -> bool {
    completed.iter().any(|(peer, last)| {
        remaining
            .get(peer)
            .and_then(VecDeque::front)
            .is_some_and(|(next, _)| next <= last)
    })
}
