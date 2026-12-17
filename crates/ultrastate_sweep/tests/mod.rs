// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `ultrastate_sweep`, laid out as its sources are, with the examples.

/// The explorer keeps a world in an arena this allocator gives it;
/// everything else goes to the system's, which counts what it frees.
#[cfg(all(unix, target_pointer_width = "64"))]
#[global_allocator]
static ALLOC: ultrastate_sweep::Arena<utils_tests::counted::Counted> =
    ultrastate_sweep::Arena::new(utils_tests::counted::Counted);

#[cfg(test)]
mod errors;
#[cfg(test)]
mod examples;
#[cfg(test)]
mod extensions;
#[cfg(test)]
mod refused_errors_tests;
#[cfg(test)]
mod traits;
#[cfg(test)]
mod types;
#[cfg(test)]
mod utils;
#[cfg(test)]
mod utils_tests;
