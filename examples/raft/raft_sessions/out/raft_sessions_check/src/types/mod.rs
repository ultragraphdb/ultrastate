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
// Content:    sha256 267015b8f292c817f1d358e0ea258e12e22d9efddb6de3284a63dd0094692f89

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
mod raft_sessions_cluster_model;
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
pub use raft_sessions_cluster_model::RaftSessionsClusterModel;
pub use receipt_sources::ReceiptSources;
pub use step_agreement::StepAgreement;
pub use step_reads::StepReads;
pub use successor_sets::SuccessorSets;
