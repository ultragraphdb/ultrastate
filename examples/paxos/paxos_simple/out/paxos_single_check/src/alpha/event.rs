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
// Content:    sha256 7e02b72e5ba4921bc888de7bc7a5b08747b2706472e4001a370f9e5f2971e0ec

//! α of `Event` (SynodPriest.tla:60): the record of its tag and fields.

use paxos_single::{Event, Int, Set};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Event {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match *self {
            Event::TryNewBallot { b } => try_new_ballot_record(oracle, b),
            Event::SendNextBallot { to } => send_next_ballot_record(oracle, to),
            Event::SendBeginBallot { to } => send_begin_ballot_record(oracle, to),
            Event::SendSuccess { to } => send_success_record(oracle, to),
            Event::StartPolling { q, d } => start_polling_record(oracle, (q, d)),
            Event::SendLastVote => send_last_vote_record(oracle),
            Event::SendVoted => send_voted_record(oracle),
            Event::Succeed => succeed_record(oracle),
            Event::Forget => forget_record(oracle),
            Event::NextBallot { to, b } => next_ballot_record(oracle, (to, b)),
            Event::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            } => last_vote_record(oracle, (to, b, pst, vbal, vdec)),
            Event::BeginBallot { to, b, d } => begin_ballot_record(oracle, (to, b, d)),
            Event::Voted { to, b, pst } => voted_record(oracle, (to, b, pst)),
            Event::Success { to, d } => success_record(oracle, (to, d)),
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

/// The record of the variant `SendNextBallot`.
fn send_next_ballot_record(oracle: &Oracle, to: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("SendNextBallot")),
        ("to", to.alpha(oracle)?),
    ]))
}

/// The record of the variant `SendBeginBallot`.
fn send_begin_ballot_record(oracle: &Oracle, to: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("SendBeginBallot")),
        ("to", to.alpha(oracle)?),
    ]))
}

/// The record of the variant `SendSuccess`.
fn send_success_record(oracle: &Oracle, to: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("SendSuccess")),
        ("to", to.alpha(oracle)?),
    ]))
}

/// The record of the variant `StartPolling`.
fn start_polling_record(oracle: &Oracle, (q, d): (Set, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", Value::str("StartPolling")),
        ("q", q.alpha(oracle)?),
        ("d", d.alpha(oracle)?),
    ]))
}

/// The record of the variant `SendLastVote`.
fn send_last_vote_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", Value::str("SendLastVote"))]))
}

/// The record of the variant `SendVoted`.
fn send_voted_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", Value::str("SendVoted"))]))
}

/// The record of the variant `Succeed`.
fn succeed_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", Value::str("Succeed"))]))
}

/// The record of the variant `Forget`.
fn forget_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", Value::str("Forget"))]))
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
