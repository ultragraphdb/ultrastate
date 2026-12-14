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
// Content:    sha256 ca2ceff77993de0623a6432ea13da68555880013d69a3cde63f13e79b116bd10

//! α of `LocalEvent` (SynodPriest.tla:54): the record of its tag and fields.

use paxos_single::{Int, LocalEvent, Set};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for LocalEvent {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match *self {
            LocalEvent::TryNewBallot { b } => try_new_ballot_record(oracle, b),
            LocalEvent::SendNextBallot { to } => send_next_ballot_record(oracle, to),
            LocalEvent::SendBeginBallot { to } => send_begin_ballot_record(oracle, to),
            LocalEvent::SendSuccess { to } => send_success_record(oracle, to),
            LocalEvent::StartPolling { q, d } => start_polling_record(oracle, (q, d)),
            LocalEvent::SendLastVote => send_last_vote_record(oracle),
            LocalEvent::SendVoted => send_voted_record(oracle),
            LocalEvent::Succeed => succeed_record(oracle),
            LocalEvent::Forget => forget_record(oracle),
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
