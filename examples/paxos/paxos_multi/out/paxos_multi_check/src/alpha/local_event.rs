// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 51216f5b42eab6bf17b4dd9d0bce8808d4a8d7089909327bfd091170c23b825d

//! α of `LocalEvent` (ParliamentLegislator.tla:71): the record of its tag and fields.

use paxos_multi::{Int, LocalEvent, LocalEventCase};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for LocalEvent {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            LocalEventCase::TryNewBallot { b } => try_new_ballot_record(oracle, b),
            LocalEventCase::Propose { num, d } => propose_record(oracle, (num, d)),
            LocalEventCase::Forget => forget_record(oracle),
        }
    }
}

/// The record of the variant `TryNewBallot`.
fn try_new_ballot_record(oracle: &Oracle, b: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("TryNewBallot")),
        ("b", b.alpha(oracle)?),
    ]))
}

/// The record of the variant `Propose`.
fn propose_record(oracle: &Oracle, (num, d): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("Propose")),
        ("num", num.alpha(oracle)?),
        ("d", d.alpha(oracle)?),
    ]))
}

/// The record of the variant `Forget`.
fn forget_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", Value::str("Forget"))]))
}
