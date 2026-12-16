// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// What a value carries of the node `step` took that the reads recorded so far do not cover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ValueSource {
    /// The node, whole or with some of its fields written.
    Node,
    /// The named field of the node, or a part of it.
    Field(String),
    /// A place within the named field of a copy of the node, through which it is written.
    Place(String),
    /// A struct that holds a [`ValueSource::Node`].
    Holds,
    /// Nothing beyond the recorded reads.
    Other,
}
