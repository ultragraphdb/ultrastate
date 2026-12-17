// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The tests of `src/utils` in this binary; `process_guard_tests` and `typer` run as binaries
//! of their own.

#[cfg(test)]
mod agreement_tests;
#[cfg(test)]
pub mod bounded_seq_tests;
#[cfg(test)]
pub mod except_guard_tests;
#[cfg(test)]
mod rewrite_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
pub mod step_capacity_tests;
#[cfg(test)]
mod unbound_read_tests;
