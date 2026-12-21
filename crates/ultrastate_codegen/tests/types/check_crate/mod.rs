// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

// `check_crate_fixtures_tests.rs` is a test target of its own, with its modules
// `check_crate_fixtures_edges.rs`, `check_crate_fixtures_pairs.rs` and `check_crate_bug_control.rs`.
// `check_crate_machine_tests.rs`, `check_crate_unsigned_tests.rs`,
// `check_crate_sizes_run_tests.rs` and `check_crate_in_place_tests.rs` are four more.

#[cfg(test)]
mod check_crate_decode_tests;
#[cfg(test)]
mod check_crate_receipt_text_tests;
#[cfg(test)]
mod check_crate_tests;
