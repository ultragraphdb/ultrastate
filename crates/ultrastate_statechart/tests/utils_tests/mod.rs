// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the tests share: their machines, an interpreter of rows, random graphs, and the path of a kept snapshot.

#[cfg(test)]
pub mod charts;
#[cfg(test)]
pub mod interp;
#[cfg(test)]
mod interp_tests;
#[cfg(test)]
pub mod random;
#[cfg(test)]
pub mod worlds;

#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
/// The path of the snapshot `name` kept in `tests/model`.
pub fn kept(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/model")
        .join(name)
}
