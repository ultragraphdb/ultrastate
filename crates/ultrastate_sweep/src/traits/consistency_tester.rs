// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A tester of a concurrent history's consistency.

use crate::SequentialSpec;

/// Tests whether the history of a concurrent system, recorded as the
/// operations its threads invoke and the values they return, is
/// [consistent](https://en.wikipedia.org/wiki/Consistency_model) with a
/// [`SequentialSpec`]. Implemented by
/// [`LinearizabilityTester`](crate::LinearizabilityTester) and
/// [`SequentialConsistencyTester`](crate::SequentialConsistencyTester).
pub trait ConsistencyTester<T, RefObj>
where
    RefObj: SequentialSpec,
    T: Copy,
{
    /// Records that `thread_id` invoked `op`.
    ///
    /// # Errors
    ///
    /// If the history is invalid: the thread has an operation in flight, or
    /// the history was invalid before. An inconsistent history is valid.
    fn on_invoke(&mut self, thread_id: T, op: RefObj::Op) -> Result<&mut Self, String>;

    /// Records that the operation `thread_id` has in flight returned `ret`.
    ///
    /// # Errors
    ///
    /// If the history is invalid: the thread has no operation in flight, or
    /// the history was invalid before.
    fn on_return(&mut self, thread_id: T, ret: RefObj::Ret) -> Result<&mut Self, String>;

    /// Whether the history recorded is consistent.
    fn is_consistent(&self) -> bool;

    /// Records that `thread_id` invoked `op` and it returned `ret`.
    ///
    /// # Errors
    ///
    /// As [`ConsistencyTester::on_invoke`] and
    /// [`ConsistencyTester::on_return`].
    fn on_invret(
        &mut self,
        thread_id: T,
        op: RefObj::Op,
        ret: RefObj::Ret,
    ) -> Result<&mut Self, String> {
        self.on_invoke(thread_id, op)?.on_return(thread_id, ret)
    }
}
