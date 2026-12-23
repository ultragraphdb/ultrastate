// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The tests of ultrastate_rocq. The process holds the models of one example: the tests that
//! compute cases in it use the raft example, and run `rocq_gen` for any other.

#[cfg(test)]
mod bin;
#[cfg(test)]
mod errors;
#[cfg(test)]
mod types;
#[cfg(test)]
mod utils_tests;
