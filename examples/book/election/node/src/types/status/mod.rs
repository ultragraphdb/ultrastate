// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod status_display;

use election::Node;

/// A node's state in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    node: Node,
}

impl Status {
    /// The state of `node`.
    #[must_use]
    pub fn new(node: Node) -> Self {
        Self { node }
    }
}
