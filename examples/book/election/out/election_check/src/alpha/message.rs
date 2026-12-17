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
// Content:    sha256 8410712e2617909e6700add07d1eb558f0364ab6bb3afcced544e17e7e4f34cf

//! α of `Message` (ElectionNode.tla:30): the record of its tag and fields.

use election::{Int, Message, MessageCase};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Message {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            MessageCase::Ask { to, from } => ask_record(oracle, (to, from)),
            MessageCase::Grant { to, from } => grant_record(oracle, (to, from)),
        }
    }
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
