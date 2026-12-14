// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The tests of `paxos_single_scripted`, mirroring `src/`. `scripts/` mirrors no source file: it
//! holds the scripted runs of *The Part-Time Parliament*'s scenarios, which test the generated
//! crate `paxos_single` rather than this one.

#[cfg(test)]
mod errors;
#[cfg(test)]
mod scripts;
#[cfg(test)]
mod types;
