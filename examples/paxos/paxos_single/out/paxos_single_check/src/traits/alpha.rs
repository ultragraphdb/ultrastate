// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 41fdeeda03f23319178524c4344fc980295c5b0152a7e1930919277a1cc2f804

//! The trait `Alpha`.

use ultrastate_tla::{Oracle, OracleError, Value};

/// α: a value of the generated core as its `tla-rs` value. Records, sets and functions are
/// built through the oracle, after its model has loaded and set `tla-rs`'s order of strings.
/// Each Rust field maps to one TLA+ field, and distinct values of a type map to distinct values.
pub trait Alpha {
    /// α of `self`.
    ///
    /// # Errors
    /// [`OracleError::Value`] when `tla-rs` refuses a set or function α builds.
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError>;
}
