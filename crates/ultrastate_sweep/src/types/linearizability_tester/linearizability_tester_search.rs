// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The search for an order of a history that the specification accepts and that keeps real
//! time.

use crate::{LinearizabilityTester, SequentialSpec};

impl<T, RefObj> LinearizabilityTester<T, RefObj>
where
    RefObj: Clone + SequentialSpec,
    RefObj::Op: Clone,
    RefObj::Ret: Clone,
{
    /// An order of the operations, each with its return, that the specification accepts and
    /// that keeps real time. Every returned operation is in it; an operation in flight is in it
    /// with the specification's return where taking effect was needed, or left out. `None` if
    /// there is no such order or the history is invalid.
    pub fn serialized_history(&self) -> Option<Vec<(RefObj::Op, RefObj::Ret)>> {
        if !self.valid {
            return None;
        }
        let mut placed = vec![false; self.calls.len()];
        let mut order = Vec::with_capacity(self.calls.len());
        self.place(&self.reference, &mut placed, &mut order)
            .then_some(order)
    }

    /// Extends `order`, which leaves `reference` as it is, until every returned operation is
    /// placed: tries each operation that may come next, in the order invoked, and backtracks.
    /// An operation may come next when no unplaced returned operation returned before it was
    /// invoked.
    fn place(
        &self,
        reference: &RefObj,
        placed: &mut [bool],
        order: &mut Vec<(RefObj::Op, RefObj::Ret)>,
    ) -> bool {
        let earliest_return = (self.calls.iter().zip(placed.iter()))
            .filter(|(_, &done)| !done)
            .filter_map(|(call, _)| call.returned.as_ref().map(|(at, _)| *at))
            .min();
        let Some(horizon) = earliest_return else {
            return true;
        };
        for (index, call) in self.calls.iter().enumerate() {
            if placed[index] || call.invoked > horizon {
                continue;
            }
            let mut next = reference.clone();
            let ret = match &call.returned {
                Some((_, ret)) if next.is_valid_step(&call.op, ret) => ret.clone(),
                Some(_) => continue,
                None => next.invoke(&call.op),
            };
            placed[index] = true;
            order.push((call.op.clone(), ret));
            if self.place(&next, placed, order) {
                return true;
            }
            let _: Option<(RefObj::Op, RefObj::Ret)> = order.pop();
            placed[index] = false;
        }
        false
    }
}
