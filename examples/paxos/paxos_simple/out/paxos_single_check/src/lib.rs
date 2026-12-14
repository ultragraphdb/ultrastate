// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 06:26:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 5f58f20cbbf8, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 50665fa300c982915ac563911e40b721e2b85b2e9c84667f0a2d5b2c45fd15c0

//! The conformance checks of `paxos_single`, generated from `SynodCluster.tla`: α of each type of
//! the core to its `tla-rs` value and its inverse, the cluster as an `ultrastate_sweep` model, α
//! checked against `InitNode` and over every value of each small type, step agreement with `Step`
//! on the pairs the exploration applies and on those the obligations admit, and equal successor
//! sets against `Next`, through `ultrastate_tla`'s oracle, and the binary `paxos_single_check` that
//! runs them. The core stays free of `tla-rs` and of `std`.

mod alpha;
mod decode;
mod errors;
mod traits;
mod types;
mod utils;
mod values;

pub use errors::{CheckError, DecodeError};
pub use traits::{Alpha, AlphaState, Decode};
pub use types::{
    AlphaCheck, AlphaCount, CheckArgs, CheckMode, CheckReport, EdgeCounts, ObligationSteps,
    StepAgreement, SuccessorSets, SynodClusterModel,
};
pub use utils::receipt::write_receipt;
pub use utils::run::run;
