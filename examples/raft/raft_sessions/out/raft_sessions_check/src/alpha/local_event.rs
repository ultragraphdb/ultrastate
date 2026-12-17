// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 599d96802089eb64a9a5a38488f441190df425b1290a57ac604dff41ddf65a67

//! α of `LocalEvent` (RaftSessions.tla:46): the record of its tag and fields.

use raft_sessions::{Int, LocalEvent, LocalEventCase};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for LocalEvent {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            LocalEventCase::Apply { client, serial } => apply_record(oracle, (client, serial)),
            LocalEventCase::Ship { to } => ship_record(oracle, to),
            LocalEventCase::Restart => restart_record(oracle),
        }
    }
}

/// The record of the variant `Apply`.
fn apply_record(oracle: &Oracle, (client, serial): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Apply")),
        ("client", client.alpha(oracle)?),
        ("serial", serial.alpha(oracle)?),
    ]))
}

/// The record of the variant `Ship`.
fn ship_record(oracle: &Oracle, to: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Ship")),
        ("to", to.alpha(oracle)?),
    ]))
}

/// The record of the variant `Restart`.
fn restart_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Restart"))]))
}
