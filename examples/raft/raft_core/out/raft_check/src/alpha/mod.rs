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
// Content:    sha256 5b36033c91595c72d90c2ea5ce8325aa1064685de73cdd8a912e0860eaeb0651

//! α: each type of `raft` as its `tla-rs` value, one module per type, and α of the integers,
//! Booleans, sets of integers, functions and sequences the types hold.

mod entry;
mod entry_seq1;
mod entry_seq2;
mod event;
mod index_term_value_set;
mod local_event;
mod message;
mod message_seq2;
mod message_set;
mod node;
mod node_out;
mod raft_cluster;
mod role;
mod term_index_term_value_set;
mod term_server_set;

use raft::{Int, Set};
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
