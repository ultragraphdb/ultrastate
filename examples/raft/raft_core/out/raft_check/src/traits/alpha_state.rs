// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 f084a5830107f6c504e7b556cb6110801d8c3d01324e2cf5e542986b4d467793

//! The trait `AlphaState`.

use std::sync::Arc;

use ultrastate_tla::{Oracle, OracleError, Value};

use crate::DecodeError;

/// α of a cluster state: α of each variable, in the order the specification declares them, as
/// the oracle takes a state.
pub trait AlphaState {
    /// α of `self`, one value per variable.
    ///
    /// # Errors
    /// [`OracleError::Value`] when `tla-rs` refuses a set or function α builds.
    fn alpha_state(&self, oracle: &Oracle) -> Result<Arc<[Value]>, OracleError>;

    /// Whether `state` holds one value per variable and decoding each gives the variable of
    /// `self`: with `state` α of `self`, α's inverse gives `self` back.
    ///
    /// # Errors
    /// The [`DecodeError`] of a value that does not decode.
    fn state_decoded_from(&self, state: &[Value]) -> Result<bool, DecodeError>;
}
