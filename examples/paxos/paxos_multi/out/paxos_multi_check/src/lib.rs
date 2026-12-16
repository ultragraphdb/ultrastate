// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 5caceb21a60ccd8ed1056693e5dce65f42fca4f77472080781d56bd989d2af7a

//! The conformance checks of `paxos_multi`, generated from `ParliamentCluster.tla`: α of each type
//! of the core to its `tla-rs` value and its inverse, the cluster as an `ultrastate_sweep` model,
//! α checked against `InitNode` and over every value of each small type, step agreement with
//! `Step` on the pairs the exploration applies and on those the obligations admit, and equal
//! successor sets against `Next`, through `ultrastate_tla`'s oracle, the receipt that runs them
//! all, and the binary `paxos_multi_check` that runs them. The core stays free of `tla-rs` and of
//! `std`.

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
    EdgeCounts, ObligationSteps, ParliamentClusterModel, StepAgreement, SuccessorSets,
};
pub use utils::receipt::{verify_receipt, write_receipt};
pub use utils::run::run;
