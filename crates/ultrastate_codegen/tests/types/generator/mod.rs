// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

// `generator_cluster_oracle_tests` and `generator_cluster_wide_tests` are test targets of their
// own (`Cargo.toml`): each process holds the model of its fixture.

#[cfg(test)]
mod generator_cluster_tests;
#[cfg(test)]
mod generator_tests;
