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
// Content:    sha256 ec15cb1c6267aba1c434b730f9869cb2aaa1257d971f22c4bae41dc8ed99ea9d

//! The types of the checks, one module each.

mod alpha_check;
mod alpha_count;
mod check_args;
mod check_mode;
mod check_report;
mod conformance_receipt;
mod control_run;
mod edge_counts;
mod obligation_steps;
mod receipt_sources;
mod step_agreement;
mod step_reads;
mod successor_sets;
mod synod_cluster_model;

pub use alpha_check::AlphaCheck;
pub use alpha_count::AlphaCount;
pub use check_args::CheckArgs;
pub use check_mode::CheckMode;
pub use check_report::CheckReport;
pub use conformance_receipt::ConformanceReceipt;
pub use control_run::ControlRun;
pub use edge_counts::EdgeCounts;
pub use obligation_steps::ObligationSteps;
pub use receipt_sources::ReceiptSources;
pub use step_agreement::StepAgreement;
pub use step_reads::StepReads;
pub use successor_sets::SuccessorSets;
pub use synod_cluster_model::SynodClusterModel;
