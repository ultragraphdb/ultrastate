// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use crate::RustType;

/// The slots of one frame of the resolved tree: each bound local's Rust name and type.
pub(crate) struct Frame {
    /// The frame the definition of this one captured.
    pub parent: Option<usize>,
    /// The locals by slot.
    pub slots: HashMap<usize, (String, RustType)>,
}
