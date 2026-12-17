// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The check of one Synod node on a simulated disk, and what it measures, level by level.

/// Longshore's explorer keeps a world in an arena this allocator gives it; everything else goes to
/// the system's.
#[cfg(unix)]
#[global_allocator]
static ALLOC: longshore_explore::arena::Arena<std::alloc::System> =
    longshore_explore::arena::Arena::new(std::alloc::System);

#[cfg(test)]
mod levels;
#[cfg(test)]
mod types;
#[cfg(test)]
mod utils_tests;
