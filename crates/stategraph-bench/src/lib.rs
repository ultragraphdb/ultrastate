// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Benchmarks of `stategraph`. The crate holds its benches only
//! (`benches/dispatch`): `cargo bench -p stategraph-bench --bench dispatch`.
//! It is a crate of its own so that building it never builds `stategraph`
//! with the `cover` feature its own tests turn on.
