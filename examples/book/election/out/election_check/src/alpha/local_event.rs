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
// Content:    sha256 eb97d338edd25493ec5713684a078fad232f7b765367f478fc1c467e170e6fb5

//! α of `LocalEvent` (ElectionNode.tla:31): the record of its tag and fields.

use election::{Int, LocalEvent, LocalEventCase};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for LocalEvent {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            LocalEventCase::Campaign { to } => campaign_record(oracle, to),
            LocalEventCase::Win => win_record(oracle),
            LocalEventCase::Crash => crash_record(oracle),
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
