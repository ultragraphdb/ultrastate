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
// Content:    sha256 126a7293d1256f022b9276cb30bd5e5cbe79dbecbb12d9fbc3e54833190b61fc

//! α of `LocalEvent` (VsrReplica.tla:82): the record of its tag and fields.

use ultrastate_tla::{Oracle, OracleError, Value};
use vsr::{Int, LocalEvent, LocalEventCase};

use crate::Alpha;

impl Alpha for LocalEvent {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            LocalEventCase::ClientRequest { op } => client_request_record(oracle, op),
            LocalEventCase::Timeout => timeout_record(oracle),
            LocalEventCase::SendCommit => send_commit_record(oracle),
            LocalEventCase::SendDoViewChange => send_do_view_change_record(oracle),
            LocalEventCase::Crash => crash_record(oracle),
        }
    }
}

/// The record of the variant `ClientRequest`.
fn client_request_record(oracle: &Oracle, op: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("ClientRequest")),
        ("op", op.alpha(oracle)?),
    ]))
}

/// The record of the variant `Timeout`.
fn timeout_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Timeout"))]))
}

/// The record of the variant `SendCommit`.
fn send_commit_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("SendCommit"))]))
}

/// The record of the variant `SendDoViewChange`.
fn send_do_view_change_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("SendDoViewChange"))]))
}

/// The record of the variant `Crash`.
fn crash_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Crash"))]))
}
