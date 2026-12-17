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
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     f315cdbabf8c (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 e3fc4491bc123086609ee93f76f813e7da8bd7db186ad80fac0dfc3faa716ff1

//! The conformance checks of `election`, generated from `ElectionCluster.tla`: α of each type of
//! the core to its `tla-rs` value and its inverse, the cluster as an `ultrastate_sweep` model, α
//! checked against `InitNode` and over every value of each small type, step agreement with `Step`
//! on the pairs the exploration applies and on those the obligations admit, and equal successor
//! sets against `Next`, through `ultrastate_tla`'s oracle, the receipt that runs them all, and the
//! binary `election_check` that runs them. The core stays free of `tla-rs` and of `std`.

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
    EdgeCounts, ElectionClusterModel, ObligationSteps, ReceiptSources, StepAgreement, StepReads,
    SuccessorSets,
};
pub use utils::receipt::{verify_receipt, write_receipt};
pub use utils::run::run;
