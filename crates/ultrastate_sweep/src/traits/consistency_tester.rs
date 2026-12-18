// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A tester of a concurrent history.
//!
//! The trait follows stateright's `ConsistencyTester` (<https://github.com/stateright/stateright>);
//! this implementation is UltraState's own.

use crate::SequentialSpec;

/// Records the operations the threads of a concurrent system invoke and what they return, and
/// tells whether that history is consistent with the [`SequentialSpec`] `RefObj`. Implemented
/// by [`LinearizabilityTester`](crate::LinearizabilityTester).
pub trait ConsistencyTester<T, RefObj>
where
    RefObj: SequentialSpec,
    T: Copy,
{
    /// Records that the thread `thread_id` invoked `op`.
    ///
    /// # Errors
    ///
    /// The history becomes invalid, and stays so, if the thread has an operation in flight; an
    /// invalid history refuses every call. An inconsistent history is valid.
    fn on_invoke(&mut self, thread_id: T, op: RefObj::Op) -> Result<&mut Self, String>;

    /// Records that the operation the thread `thread_id` has in flight returned `ret`.
    ///
    /// # Errors
    ///
    /// The history becomes invalid, and stays so, if the thread has no operation in flight; an
    /// invalid history refuses every call.
    fn on_return(&mut self, thread_id: T, ret: RefObj::Ret) -> Result<&mut Self, String>;

    /// Whether the history is valid and consistent.
    fn is_consistent(&self) -> bool;

    /// Records that `thread_id` invoked `op` and that it returned `ret`.
    ///
    /// # Errors
    ///
    /// Those of [`ConsistencyTester::on_invoke`] and [`ConsistencyTester::on_return`].
    fn on_invret(
        &mut self,
        thread_id: T,
        op: RefObj::Op,
        ret: RefObj::Ret,
    ) -> Result<&mut Self, String> {
        self.on_invoke(thread_id, op)?.on_return(thread_id, ret)
    }
}
