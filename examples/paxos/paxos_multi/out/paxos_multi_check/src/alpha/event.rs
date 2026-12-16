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
// Content:    sha256 b1c5b5336c9720bdfcd52f804d914b004a47f648bfc9106860c9ea10e2ff530e

//! α of `Event` (ParliamentLegislator.tla:76): the record of its tag and fields.

use paxos_multi::{Event, EventCase, Int, Set, Vote};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Event {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            EventCase::TryNewBallot { b } => try_new_ballot_record(oracle, b),
            EventCase::Propose { num, d } => propose_record(oracle, (num, d)),
            EventCase::Forget => forget_record(oracle),
            EventCase::NextBallot { to, b, n } => next_ballot_record(oracle, (to, b, n)),
            EventCase::LastVote {
                to,
                b,
                pst,
                vote,
                known,
            } => last_vote_record(oracle, (to, b, pst, vote, known)),
            EventCase::BeginBallot { to, b, q, num, d } => {
                begin_ballot_record(oracle, (to, b, q, num, d))
            }
            EventCase::Voted { to, b, num, pst } => voted_record(oracle, (to, b, num, pst)),
            EventCase::Success { to, num, d } => success_record(oracle, (to, num, d)),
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

/// The record of the variant `NextBallot`.
fn next_ballot_record(oracle: &Oracle, (to, b, n): (Int, Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("NextBallot")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
        ("n", n.alpha(oracle)?),
    ]))
}

/// The record of the variant `LastVote`.
fn last_vote_record(
    oracle: &Oracle,
    (to, b, pst, vote, known): (Int, Int, Int, [Vote; 2], [Int; 2]),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("LastVote")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
        ("pst", pst.alpha(oracle)?),
        ("vote", vote.alpha(oracle)?),
        ("known", known.alpha(oracle)?),
    ]))
}

/// The record of the variant `BeginBallot`.
fn begin_ballot_record(
    oracle: &Oracle,
    (to, b, q, num, d): (Int, Int, Set, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("BeginBallot")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
        ("q", q.alpha(oracle)?),
        ("num", num.alpha(oracle)?),
        ("d", d.alpha(oracle)?),
    ]))
}

/// The record of the variant `Voted`.
fn voted_record(
    oracle: &Oracle,
    (to, b, num, pst): (Int, Int, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("Voted")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
        ("num", num.alpha(oracle)?),
        ("pst", pst.alpha(oracle)?),
    ]))
}

/// The record of the variant `Success`.
fn success_record(oracle: &Oracle, (to, num, d): (Int, Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("Success")),
        ("to", to.alpha(oracle)?),
        ("num", num.alpha(oracle)?),
        ("d", d.alpha(oracle)?),
    ]))
}
