// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The tests that run the program `election_node` itself. They are a binary of their own because a
//! child process briefly inherits the open sockets of the process that starts it, which would keep
//! the other tests' ports in use.

#[cfg(test)]
mod main_tests;
#[cfg(test)]
#[path = "../utils_tests/mod.rs"]
mod utils_tests;
