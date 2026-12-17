// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 00:17:27 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/config/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 aeb9cd96c44e32362fbbac56b73e13744de80a8ff9c41feecf5784064c466344

//! α of `Message` (VsrReplica.tla:69): the record of its tag and fields.

use ultrastate_tla::{Oracle, OracleError, Value};
use vsr::{Int, IntSeq1, Message, MessageCase};

use crate::Alpha;

impl Alpha for Message {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            MessageCase::Prepare { to, v, op, n, k } => prepare_record(oracle, (to, v, op, n, k)),
            MessageCase::PrepareOk { to, v, n, i } => prepare_ok_record(oracle, (to, v, n, i)),
            MessageCase::Commit { to, v, k } => commit_record(oracle, (to, v, k)),
            MessageCase::StartViewChange { to, v, i } => {
                start_view_change_record(oracle, (to, v, i))
            }
            MessageCase::DoViewChange { to, v, l, vn, k, i } => {
                do_view_change_record(oracle, (to, v, l, vn, k, i))
            }
            MessageCase::StartView { to, v, l, k } => start_view_record(oracle, (to, v, l, k)),
            MessageCase::Recovery { to, i, x } => recovery_record(oracle, (to, i, x)),
            MessageCase::RecoveryResponse { to, v, x, l, k, j } => {
                recovery_response_record(oracle, (to, v, x, l, k, j))
            }
        }
    }
}

/// The record of the variant `Prepare`.
fn prepare_record(
    oracle: &Oracle,
    (to, v, op, n, k): (Int, Int, Int, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Prepare")),
        ("to", to.alpha(oracle)?),
        ("v", v.alpha(oracle)?),
        ("op", op.alpha(oracle)?),
        ("n", n.alpha(oracle)?),
        ("k", k.alpha(oracle)?),
    ]))
}

/// The record of the variant `PrepareOk`.
fn prepare_ok_record(
    oracle: &Oracle,
    (to, v, n, i): (Int, Int, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("PrepareOk")),
        ("to", to.alpha(oracle)?),
        ("v", v.alpha(oracle)?),
        ("n", n.alpha(oracle)?),
        ("i", i.alpha(oracle)?),
    ]))
}

/// The record of the variant `Commit`.
fn commit_record(oracle: &Oracle, (to, v, k): (Int, Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Commit")),
        ("to", to.alpha(oracle)?),
        ("v", v.alpha(oracle)?),
        ("k", k.alpha(oracle)?),
    ]))
}

/// The record of the variant `StartViewChange`.
fn start_view_change_record(
    oracle: &Oracle,
    (to, v, i): (Int, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("StartViewChange")),
        ("to", to.alpha(oracle)?),
        ("v", v.alpha(oracle)?),
        ("i", i.alpha(oracle)?),
    ]))
}

/// The record of the variant `DoViewChange`.
fn do_view_change_record(
    oracle: &Oracle,
    (to, v, l, vn, k, i): (Int, Int, IntSeq1, Int, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("DoViewChange")),
        ("to", to.alpha(oracle)?),
        ("v", v.alpha(oracle)?),
        ("l", l.alpha(oracle)?),
        ("vn", vn.alpha(oracle)?),
        ("k", k.alpha(oracle)?),
        ("i", i.alpha(oracle)?),
    ]))
}

/// The record of the variant `StartView`.
fn start_view_record(
    oracle: &Oracle,
    (to, v, l, k): (Int, Int, IntSeq1, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("StartView")),
        ("to", to.alpha(oracle)?),
        ("v", v.alpha(oracle)?),
        ("l", l.alpha(oracle)?),
        ("k", k.alpha(oracle)?),
    ]))
}

/// The record of the variant `Recovery`.
fn recovery_record(oracle: &Oracle, (to, i, x): (Int, Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Recovery")),
        ("to", to.alpha(oracle)?),
        ("i", i.alpha(oracle)?),
        ("x", x.alpha(oracle)?),
    ]))
}

/// The record of the variant `RecoveryResponse`.
fn recovery_response_record(
    oracle: &Oracle,
    (to, v, x, l, k, j): (Int, Int, Int, IntSeq1, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("RecoveryResponse")),
        ("to", to.alpha(oracle)?),
        ("v", v.alpha(oracle)?),
        ("x", x.alpha(oracle)?),
        ("l", l.alpha(oracle)?),
        ("k", k.alpha(oracle)?),
        ("j", j.alpha(oracle)?),
    ]))
}
