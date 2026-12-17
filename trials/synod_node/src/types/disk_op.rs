// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `DiskOp`.

use crate::Place;

/// One operation on the file that holds a node's record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(
    clippy::exhaustive_enums,
    reason = "an implementation has to know every operation"
)]
pub enum DiskOp {
    /// Opens the file, and creates it if it is missing.
    Create,
    /// Opens the file, which must exist.
    Open,
    /// Reads the block at a place, whole.
    Read(Place),
    /// Writes the block to a place, whole.
    Write(Place),
    /// Returns once the disk itself holds what was written to the file.
    Sync,
    /// Returns once the disk itself holds the file's name.
    SyncDirectory,
}
