// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `DiskOp`.

/// One operation on the files of a node: its record, and the new record that is to replace it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(
    clippy::exhaustive_enums,
    reason = "an implementation has to know every operation"
)]
pub enum DiskOp {
    /// Reads the record, whole.
    Read,
    /// Creates the file of the new record, or empties the one left over, and writes it whole.
    Write,
    /// Returns once the disk itself holds the new record.
    Sync,
    /// Gives the new record the name of the record, and so replaces it, whole or not at all.
    Rename,
    /// Returns once the disk itself holds the names.
    SyncDirectory,
}
