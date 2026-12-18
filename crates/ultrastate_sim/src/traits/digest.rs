// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the digest of `longshore_common`),
// Apache-2.0.

//! A part of a world that goes into a digest, leaving out what only records
//! history.

use crate::Digester;

/// A part of a world that goes into a digest: everything that can change
/// what the world does next, and nothing that only records how it was
/// reached. A plain value derives [`Hash`](std::hash::Hash) and is added
/// whole with [`Digester::add`]; a part that leaves something out
/// implements this instead, so that its partial view is never mistaken for
/// an ordinary hash.
pub trait Digest {
    /// Add what decides this part's future to `d`.
    fn digest(&self, d: &mut Digester);
}
