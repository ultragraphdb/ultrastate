// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A sequential reference object, the specification a concurrent system's
//! history is checked against.

/// A sequential "reference object" (an operational specification) against
/// which a [`ConsistencyTester`](crate::ConsistencyTester) checks the
/// history of a concurrent system.
pub trait SequentialSpec: Sized {
    /// The operations, often an enum.
    type Op;

    /// The values the operations return, often an enum or an [`Option`].
    type Ret: PartialEq;

    /// Invokes `op` on the object.
    fn invoke(&mut self, op: &Self::Op) -> Self::Ret;

    /// Whether invoking `op` may return `ret`; invokes `op`. An
    /// implementation may override it to spare the clone `invoke` needs.
    fn is_valid_step(&mut self, op: &Self::Op, ret: &Self::Ret) -> bool {
        &self.invoke(op) == ret
    }

    /// Whether `ops`, a sequential history of operations and their returns,
    /// is valid for the object.
    fn is_valid_history(&mut self, ops: impl IntoIterator<Item = (Self::Op, Self::Ret)>) -> bool {
        ops.into_iter()
            .all(|(op, ret)| self.is_valid_step(&op, &ret))
    }
}
