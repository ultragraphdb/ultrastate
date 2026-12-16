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
// Content:    sha256 0442a65701c36566a8f86640d775a7bc70b9d362b7b00141e1c2670e2484c917

//! α: each type of `paxos_single` as its `tla-rs` value, one module per type, and α of the
//! integers, Booleans, sets of integers, functions and sequences the types hold.

mod ballot_decree_set;
mod event;
mod local_event;
mod message;
mod message_set;
mod node;
mod node_out;
mod status;
mod synod_cluster;
mod vote_slot;

use paxos_single::{Int, Set};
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
