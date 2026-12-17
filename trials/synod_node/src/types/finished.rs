// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `Finished`.

/// How a disk operation ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(
    clippy::exhaustive_enums,
    reason = "an implementation has to know every end"
)]
pub enum Finished {
    /// The whole of it was done.
    Done,
    /// There is no such file. Only [`DiskOp::Open`](crate::DiskOp::Open) ends so.
    Missing,
    /// It failed, or was done in part.
    Failed,
}
