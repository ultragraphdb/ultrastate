// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The sequential specification a concurrent history is checked against.
//!
//! The trait follows stateright's `SequentialSpec` (<https://github.com/stateright/stateright>);
//! this implementation is UltraState's own.

/// An object whose operations take effect one at a time: the reference a
/// [`ConsistencyTester`](crate::ConsistencyTester) holds a concurrent history to.
pub trait SequentialSpec: Sized {
    /// An operation.
    type Op;

    /// What an operation returns.
    type Ret: PartialEq;

    /// Applies `op` and returns what it returns.
    fn invoke(&mut self, op: &Self::Op) -> Self::Ret;

    /// Applies `op`; whether it may return `ret`. By default, whether it returns `ret`; an
    /// implementation may compare without building the return.
    fn is_valid_step(&mut self, op: &Self::Op, ret: &Self::Ret) -> bool {
        self.invoke(op) == *ret
    }

    /// Applies each operation of `ops` in turn; whether each may return the value it is paired
    /// with. Stops at the first that may not.
    fn is_valid_history(&mut self, ops: impl IntoIterator<Item = (Self::Op, Self::Ret)>) -> bool {
        ops.into_iter()
            .all(|(op, ret)| self.is_valid_step(&op, &ret))
    }
}
