// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A state on the model checker's frontier.

use crate::utils::trail::Trail;

/// A state generated and not yet visited, with the path that first generated it and that
/// path's length.
pub(crate) struct Entry<S> {
    pub(crate) state: S,
    pub(crate) trail: Trail,
    pub(crate) depth: usize,
}
