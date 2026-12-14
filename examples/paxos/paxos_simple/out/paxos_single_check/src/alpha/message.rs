// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:55:55 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 c7901311e49d9a70064617f677b85bb09fe89c27ffb67976e26f55e88f74783c

//! α of `Message` (SynodPriest.tla:46): the record of its tag and fields.

use paxos_single::{Int, Message};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Message {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match *self {
            Message::NextBallot { to, b } => next_ballot_record(oracle, (to, b)),
            Message::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            } => last_vote_record(oracle, (to, b, pst, vbal, vdec)),
            Message::BeginBallot { to, b, d } => begin_ballot_record(oracle, (to, b, d)),
            Message::Voted { to, b, pst } => voted_record(oracle, (to, b, pst)),
            Message::Success { to, d } => success_record(oracle, (to, d)),
        }
    }
}

/// The record of the variant `NextBallot`.
fn next_ballot_record(oracle: &Oracle, (to, b): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("NextBallot")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
    ]))
}

/// The record of the variant `LastVote`.
fn last_vote_record(
    oracle: &Oracle,
    (to, b, pst, vbal, vdec): (Int, Int, Int, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("LastVote")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
        ("pst", pst.alpha(oracle)?),
        ("vbal", vbal.alpha(oracle)?),
        ("vdec", vdec.alpha(oracle)?),
    ]))
}

/// The record of the variant `BeginBallot`.
fn begin_ballot_record(oracle: &Oracle, (to, b, d): (Int, Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("BeginBallot")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
        ("d", d.alpha(oracle)?),
    ]))
}

/// The record of the variant `Voted`.
fn voted_record(oracle: &Oracle, (to, b, pst): (Int, Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("Voted")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
        ("pst", pst.alpha(oracle)?),
    ]))
}

/// The record of the variant `Success`.
fn success_record(oracle: &Oracle, (to, d): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("Success")),
        ("to", to.alpha(oracle)?),
        ("d", d.alpha(oracle)?),
    ]))
}
