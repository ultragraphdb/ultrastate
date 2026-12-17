// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:52:18 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 7320dc4d7283c3ef556d648138d857cf1c2fd940501f10db2fc6b7c9b43b8474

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
mod parliament_cluster_model;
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
pub use parliament_cluster_model::ParliamentClusterModel;
pub use receipt_sources::ReceiptSources;
pub use step_agreement::StepAgreement;
pub use step_reads::StepReads;
pub use successor_sets::SuccessorSets;
