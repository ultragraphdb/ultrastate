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
// Content:    sha256 38c2eb16ffa1d063326261a539e04cc1545da77c284b528aff2f17e2867e2493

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
mod raft_transfer_cluster_model;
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
pub use obligation_steps::ObligationSteps;
pub use raft_transfer_cluster_model::RaftTransferClusterModel;
pub use receipt_sources::ReceiptSources;
pub use step_agreement::StepAgreement;
pub use step_reads::StepReads;
pub use successor_sets::SuccessorSets;
