// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 097f85e930abc2934392660f3518c8bd9ec60221b44d896ff6cd242b18106838

//! The conformance checks of `raft_sessions`, generated from `RaftSessionsCluster.tla`: α of each
//! type of the core to its `tla-rs` value and its inverse, the cluster as an `ultrastate_sweep`
//! model, α checked against `InitNode` and over every value of each small type, step agreement
//! with `Step` on the pairs the exploration applies and on those the obligations admit, and equal
//! successor sets against `Next`, through `ultrastate_tla`'s oracle, the receipt that runs them
//! all, and the binary `raft_sessions_check` that runs them. The core stays free of `tla-rs` and of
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
    EdgeCounts, ObligationSteps, RaftSessionsClusterModel, ReceiptSources, StepAgreement,
    StepReads, SuccessorSets,
};
pub use utils::receipt::{verify_receipt, write_receipt};
pub use utils::run::run;
