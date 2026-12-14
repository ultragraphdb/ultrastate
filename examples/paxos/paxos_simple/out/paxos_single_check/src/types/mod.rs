// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 e03bf71af9b05809e03eb23ef7ae7870b9b63a24741a6b1512f86bd689cccad0

//! The types of the checks, one module each.

mod check_args;
mod check_mode;
mod check_report;
mod edge_counts;
mod step_agreement;
mod successor_sets;
mod synod_cluster_model;

pub use check_args::CheckArgs;
pub use check_mode::CheckMode;
pub use check_report::CheckReport;
pub use edge_counts::EdgeCounts;
pub use step_agreement::StepAgreement;
pub use successor_sets::SuccessorSets;
pub use synod_cluster_model::SynodClusterModel;
