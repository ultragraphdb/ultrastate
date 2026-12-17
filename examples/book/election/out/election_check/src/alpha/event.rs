// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 92a61455e6efc37e9754ddf51a0fff40f9a3c226c57cf167427a4c295169a32a

//! α of `Event` (ElectionNode.tla:32): the record of its tag and fields.

use election::{Event, EventCase, Int};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Event {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            EventCase::Campaign { to } => campaign_record(oracle, to),
            EventCase::Win => win_record(oracle),
            EventCase::Crash => crash_record(oracle),
            EventCase::Ask { to, from } => ask_record(oracle, (to, from)),
            EventCase::Grant { to, from } => grant_record(oracle, (to, from)),
        }
    }
}

/// The record of the variant `Campaign`.
fn campaign_record(oracle: &Oracle, to: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Campaign")),
        ("to", to.alpha(oracle)?),
    ]))
}

/// The record of the variant `Win`.
fn win_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Win"))]))
}

/// The record of the variant `Crash`.
fn crash_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Crash"))]))
}

/// The record of the variant `Ask`.
fn ask_record(oracle: &Oracle, (to, from): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Ask")),
        ("to", to.alpha(oracle)?),
        ("from", from.alpha(oracle)?),
    ]))
}

/// The record of the variant `Grant`.
fn grant_record(oracle: &Oracle, (to, from): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Grant")),
        ("to", to.alpha(oracle)?),
        ("from", from.alpha(oracle)?),
    ]))
}
