// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The error `RecordError`.

/// Why bytes that were read are not this node's record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RecordError {
    /// The record belongs to another group.
    Group,
    /// The record belongs to another node.
    Node,
    /// A field has a value that the specification does not know.
    Value,
}
