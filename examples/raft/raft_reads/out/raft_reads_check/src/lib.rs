// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 89d2388d96118f127c6c4db84b91599b5b01234386579dd7ab3175406b23a634

//! The conformance checks of `raft_reads`, generated from `RaftReadsCluster.tla`: α of each type
//! of the core to its `tla-rs` value and its inverse, the cluster as an `ultrastate_sweep` model,
//! α checked against `InitNode` and over every value of each small type, step agreement with
//! `Step` on the pairs the exploration applies and on those the obligations admit, and equal
//! successor sets against `Next`, through `ultrastate_tla`'s oracle, the receipt that runs them
//! all, and the binary `raft_reads_check` that runs them. The core stays free of `tla-rs` and of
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
    EdgeCounts, ObligationSteps, RaftReadsClusterModel, ReceiptSources, StepAgreement, StepReads,
    SuccessorSets,
};
pub use utils::receipt::{verify_receipt, write_receipt};
pub use utils::run::run;
