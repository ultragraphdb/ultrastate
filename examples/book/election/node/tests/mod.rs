// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The tests of `election_node`, mirroring `src/`. `utils_tests/` holds the folders and ports the
//! tests use, and `program/`, a test binary of its own, the tests of `src/main.rs`.
//! `src/utils/wire.rs` is private and tested through `Network`.

#[cfg(test)]
mod errors;
#[cfg(test)]
mod types;
#[cfg(test)]
mod utils_tests;
