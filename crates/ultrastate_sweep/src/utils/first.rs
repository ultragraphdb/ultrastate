// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! The first list of answers to reach a quiet point's digest.

/// The first list of answers to reach a digest, the steps it took, and
/// whether a second list has been audited against it.
pub(crate) struct First {
    pub(crate) prefix: Vec<u16>,
    pub(crate) steps: u32,
    pub(crate) audited: bool,
}
