// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 45b0e6216ee4e91d3c2daa29a2e5b0199f4e46887dbdd160b530569e297f3e57

//! The conformance checks of `vsr`, generated from `VsrCluster.tla`: α of each type of the core to
//! its `tla-rs` value and its inverse, the cluster as an `ultrastate_sweep` model, α checked
//! against `InitNode` and over every value of each small type, step agreement with `Step` on the
//! pairs the exploration applies and on those the obligations admit, and equal successor sets
//! against `Next`, through `ultrastate_tla`'s oracle, the receipt that runs them all, and the
//! binary `vsr_check` that runs them. The core stays free of `tla-rs` and of `std`.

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
    EdgeCounts, ObligationSteps, StepAgreement, SuccessorSets, VsrClusterModel,
};
pub use utils::receipt::{verify_receipt, write_receipt};
pub use utils::run::run;
