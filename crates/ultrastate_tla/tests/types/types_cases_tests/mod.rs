// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Typing cases that each hold a model of their own. A process holds one model, so each test
//! re-runs this binary on itself, filtered to that test, in a child process.

#[cfg(test)]
mod cluster_types_cases_tests;
#[cfg(test)]
mod node_types_cases_tests;
#[cfg(test)]
mod process;
