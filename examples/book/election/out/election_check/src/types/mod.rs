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
// Content:    sha256 16e916d5488dc0bad3b4d927727c3c99154ef5a8512d5b0e7af481e57ba34349

//! The types of the checks, one module each.

mod alpha_check;
mod alpha_count;
mod check_args;
mod check_mode;
mod check_report;
mod conformance_receipt;
mod control_run;
mod edge_counts;
mod election_cluster_model;
mod obligation_steps;
mod receipt_sources;
mod step_agreement;
mod step_reads;
mod successor_sets;

pub use alpha_check::AlphaCheck;
pub use alpha_count::AlphaCount;
pub use check_args::CheckArgs;
pub use check_mode::CheckMode;
pub use check_report::CheckReport;
pub use conformance_receipt::ConformanceReceipt;
pub use control_run::ControlRun;
pub use edge_counts::EdgeCounts;
pub use election_cluster_model::ElectionClusterModel;
pub use obligation_steps::ObligationSteps;
pub use receipt_sources::ReceiptSources;
pub use step_agreement::StepAgreement;
pub use step_reads::StepReads;
pub use successor_sets::SuccessorSets;
