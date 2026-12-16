// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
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
