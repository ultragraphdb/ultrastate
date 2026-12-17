// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 62bf241fe4d376bed110d624a9f4fac4a8c00e215d9abe2e4635c4460954d0fd

//! The conformance checks of `paxos_single`, generated from `SynodCluster.tla`: α of each type of
//! the core to its `tla-rs` value and its inverse, the cluster as an `ultrastate_sweep` model, α
//! checked against `InitNode` and over every value of each small type, step agreement with `Step`
//! on the pairs the exploration applies and on those the obligations admit, and equal successor
//! sets against `Next`, through `ultrastate_tla`'s oracle, the receipt that runs them all, and the
//! binary `paxos_single_check` that runs them. The core stays free of `tla-rs` and of `std`.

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
    AlphaCheck, AlphaCount, CheckArgs, CheckMode, CheckReport, ConformanceReceipt, ControlRun,
    EdgeCounts, ObligationSteps, ReceiptSources, StepAgreement, StepReads, SuccessorSets,
    SynodClusterModel,
};
pub use utils::receipt::{verify_receipt, write_receipt};
pub use utils::run::run;
