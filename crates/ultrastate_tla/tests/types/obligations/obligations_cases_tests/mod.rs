// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Obligation cases that each hold a model of their own: the spike's mutants of the Synod
//! priest, the priest at larger bounds, and the fixtures for tags and abstraction. A process
//! holds one model, so each test re-runs this binary on itself, filtered to that test, in a
//! child process.

#[cfg(test)]
mod fixture_cases_tests;
#[cfg(test)]
mod process;
#[cfg(test)]
mod synod_cases_tests;
