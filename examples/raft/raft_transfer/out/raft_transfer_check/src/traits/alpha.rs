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
