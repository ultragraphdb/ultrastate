// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 00:17:05 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 10db3094245956d7844722999a5ed65d2d170b947192e60f942c32616addc396

//! α of `Event` (SynodPriest.tla:60): the record of its tag and fields.

use paxos_single::{Event, EventCase, Int, Set};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Event {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            EventCase::TryNewBallot { b } => try_new_ballot_record(oracle, b),
            EventCase::SendNextBallot { to } => send_next_ballot_record(oracle, to),
            EventCase::SendBeginBallot { to } => send_begin_ballot_record(oracle, to),
            EventCase::SendSuccess { to } => send_success_record(oracle, to),
            EventCase::StartPolling { q, d } => start_polling_record(oracle, (q, d)),
            EventCase::SendLastVote => send_last_vote_record(oracle),
            EventCase::SendVoted => send_voted_record(oracle),
            EventCase::Succeed => succeed_record(oracle),
            EventCase::Forget => forget_record(oracle),
            EventCase::NextBallot { to, b } => next_ballot_record(oracle, (to, b)),
            EventCase::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            } => last_vote_record(oracle, (to, b, pst, vbal, vdec)),
            EventCase::BeginBallot { to, b, d } => begin_ballot_record(oracle, (to, b, d)),
            EventCase::Voted { to, b, pst } => voted_record(oracle, (to, b, pst)),
            EventCase::Success { to, d } => success_record(oracle, (to, d)),
        }
    }
}

/// The record of the variant `TryNewBallot`.
fn try_new_ballot_record(oracle: &Oracle, b: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("TryNewBallot")),
        ("b", b.alpha(oracle)?),
    ]))
}

/// The record of the variant `SendNextBallot`.
fn send_next_ballot_record(oracle: &Oracle, to: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("SendNextBallot")),
        ("to", to.alpha(oracle)?),
    ]))
}

/// The record of the variant `SendBeginBallot`.
fn send_begin_ballot_record(oracle: &Oracle, to: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("SendBeginBallot")),
        ("to", to.alpha(oracle)?),
    ]))
}

/// The record of the variant `SendSuccess`.
fn send_success_record(oracle: &Oracle, to: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("SendSuccess")),
        ("to", to.alpha(oracle)?),
    ]))
}

/// The record of the variant `StartPolling`.
fn start_polling_record(oracle: &Oracle, (q, d): (Set, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("StartPolling")),
        ("q", q.alpha(oracle)?),
        ("d", d.alpha(oracle)?),
    ]))
}

/// The record of the variant `SendLastVote`.
fn send_last_vote_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("SendLastVote"))]))
}

/// The record of the variant `SendVoted`.
fn send_voted_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("SendVoted"))]))
}

/// The record of the variant `Succeed`.
fn succeed_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Succeed"))]))
}

/// The record of the variant `Forget`.
fn forget_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Forget"))]))
}

/// The record of the variant `NextBallot`.
fn next_ballot_record(oracle: &Oracle, (to, b): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("NextBallot")),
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
        ("tag", oracle.string("LastVote")),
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
        ("tag", oracle.string("BeginBallot")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
        ("d", d.alpha(oracle)?),
    ]))
}

/// The record of the variant `Voted`.
fn voted_record(oracle: &Oracle, (to, b, pst): (Int, Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Voted")),
        ("to", to.alpha(oracle)?),
        ("b", b.alpha(oracle)?),
        ("pst", pst.alpha(oracle)?),
    ]))
}

/// The record of the variant `Success`.
fn success_record(oracle: &Oracle, (to, d): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Success")),
        ("to", to.alpha(oracle)?),
        ("d", d.alpha(oracle)?),
    ]))
}
