// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 04:36:43 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 4023ec25d366, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 1279f5beb13917a6071eb0c8a1a81fa154660666101b17897b7ddc0149d699fa

//! The conformance checks of `paxos_single`, generated from `SynodCluster.tla`: α of each type of
//! the core to its `tla-rs` value, the cluster as an `ultrastate_sweep` model, α checked against
//! `InitNode` and over every value of each small type, step agreement with `Step` and equal
//! successor sets against `Next` through `ultrastate_tla`'s oracle, and the binary
//! `paxos_single_check` that runs them. The core stays free of `tla-rs` and of `std`.

mod alpha;
mod errors;
mod traits;
mod types;
mod utils;
mod values;

pub use errors::CheckError;
pub use traits::{Alpha, AlphaState};
pub use types::{
    AlphaCheck, AlphaCount, CheckArgs, CheckMode, CheckReport, EdgeCounts, StepAgreement,
    SuccessorSets, SynodClusterModel,
};
pub use utils::receipt::write_receipt;
pub use utils::run::run;
