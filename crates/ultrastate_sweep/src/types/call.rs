// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One operation of a recorded concurrent history.

/// An operation a thread invoked, the time it was invoked, and, once it returned, the time it
/// returned and its return. Times are positions on one clock that each invocation and each
/// return advance.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Call<T, Op, Ret> {
    pub(crate) thread: T,
    pub(crate) op: Op,
    pub(crate) invoked: usize,
    pub(crate) returned: Option<(usize, Ret)>,
}
