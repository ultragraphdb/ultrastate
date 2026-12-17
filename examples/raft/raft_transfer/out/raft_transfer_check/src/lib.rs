// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 5b7d6a4c2c83e67aca95aecb1fb3d73d1bde10d1e4d132cb19d7c9c38411162b

//! The conformance checks of `raft_transfer`, generated from `RaftTransferCluster.tla`: α of each
//! type of the core to its `tla-rs` value and its inverse, the cluster as an `ultrastate_sweep`
//! model, α checked against `InitNode` and over every value of each small type, step agreement
//! with `Step` on the pairs the exploration applies and on those the obligations admit, and equal
//! successor sets against `Next`, through `ultrastate_tla`'s oracle, the receipt that runs them
//! all, and the binary `raft_transfer_check` that runs them. The core stays free of `tla-rs` and of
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
    EdgeCounts, ObligationSteps, RaftTransferClusterModel, ReceiptSources, StepAgreement,
    StepReads, SuccessorSets,
};
pub use utils::receipt::{verify_receipt, write_receipt};
pub use utils::run::run;
