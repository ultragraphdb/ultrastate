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
// Content:    sha256 a8ac87e40751116c580f2222f0e3df72a924506b4b31a91ff8bb4f29ce47d563

//! α: each type of `raft_sessions` as its `tla-rs` value, one module per type, and α of the
//! integers, Booleans, sets of integers, functions and sequences the types hold.

mod command;
mod command_seq2;
mod event;
mod local_event;
mod message;
mod message_set;
mod node;
mod node_out;
mod raft_sessions_cluster;

use raft_sessions::{Int, Set};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

/// A Boolean as itself.
impl Alpha for bool {
    fn alpha(&self, _: &Oracle) -> Result<Value, OracleError> {
        Ok(Value::Bool(*self))
    }
}

/// A set of integers as the set of the positions of its bits, over every bit of `Set`.
impl Alpha for Set {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let members = (0_i32..)
            .zip(0..Set::BITS)
            .filter(|(_, bit)| (*self >> bit) & 1 == 1)
            .map(|(x, _)| Value::Int(x))
            .collect();
        oracle.set(members)
    }
}

/// A function over `0..N` as the function from each index to α of its element.
impl<T: Alpha, const N: usize> Alpha for [T; N] {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let pairs = (0_i32..)
            .zip(self)
            .map(|(k, x)| Ok((Value::Int(k), x.alpha(oracle)?)))
            .collect::<Result<Vec<_>, OracleError>>()?;
        oracle.function(pairs)
    }
}

/// A sequence of at most one element as `<<>>` or `<<x>>`.
impl<T: Alpha> Alpha for Option<T> {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let items = self
            .iter()
            .map(|x| x.alpha(oracle))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Value::tuple(items))
    }
}

/// An integer as stored, as itself.
impl Alpha for Int {
    fn alpha(&self, _: &Oracle) -> Result<Value, OracleError> {
        Ok(Value::Int(i32::from(*self)))
    }
}

/// An integer as computed, as itself.
impl Alpha for i32 {
    fn alpha(&self, _: &Oracle) -> Result<Value, OracleError> {
        Ok(Value::Int(*self))
    }
}
