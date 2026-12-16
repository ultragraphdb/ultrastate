// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:47:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 7a4bc257716eec3bf1da0e03e67465dc31589a402b74ebbb5426e540c65f7740
// Commit:     6eb8b1d88552 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/MCRaftCluster.cfg examples/raft/out
// Content:    sha256 bdb02d5256c427e64c8f93f1039a062fcb10522804625ce6bb6771ff5dbb9768

//! The conformance checks of `raft`, generated from `RaftCluster.tla`: α of each type of the core
//! to its `tla-rs` value and its inverse, the cluster as an `ultrastate_sweep` model, α checked
//! against `InitNode` and over every value of each small type, step agreement with `Step` on the
//! pairs the exploration applies and on those the obligations admit, and equal successor sets
//! against `Next`, through `ultrastate_tla`'s oracle, the receipt that runs them all, and the
//! binary `raft_check` that runs them. The core stays free of `tla-rs` and of `std`.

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
    EdgeCounts, ObligationSteps, RaftClusterModel, StepAgreement, SuccessorSets,
};
pub use utils::receipt::{verify_receipt, write_receipt};
pub use utils::run::run;
