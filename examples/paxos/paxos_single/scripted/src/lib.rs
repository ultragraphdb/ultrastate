// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The scenarios of *The Part-Time Parliament* replayed on the generated Synod cluster of
//! `paxos_single`. The tests hold the scripts, each a list of events applied from the initial
//! state with the states and messages the paper prescribes. [`ScriptedRun`] applies each event
//! through the cluster's `actions` and `next`, and checks each step against the specification
//! through `tla-rs`, so a script that asserts what the code does rather than what the
//! specification says fails.

mod errors;
mod types;

pub use errors::ScriptError;
pub use types::ScriptedRun;
