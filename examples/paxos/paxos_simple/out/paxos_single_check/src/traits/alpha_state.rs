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
// Content:    sha256 d64097477b5f01f04a99bef0ff97f40ab8e3910f65ee8ee1e5df7fd75f165042

//! The trait `AlphaState`.

use std::sync::Arc;

use ultrastate_tla::{Oracle, OracleError, Value};

/// α of a cluster state: α of each variable, in the order the specification declares them, as
/// the oracle takes a state.
pub trait AlphaState {
    /// α of `self`, one value per variable.
    ///
    /// # Errors
    /// [`OracleError::Value`] when `tla-rs` refuses a set or function α builds.
    fn alpha_state(&self, oracle: &Oracle) -> Result<Arc<[Value]>, OracleError>;
}
