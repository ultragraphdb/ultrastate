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
// Content:    sha256 0183836c9ca98c55e9348c166dc1cb278f8b966090292e3349e83aa748fedc01

//! α of `Event` (RaftSessions.tla:49): the record of its tag and fields.

use raft_sessions::{Event, EventCase, Int};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Event {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            EventCase::Apply { client, serial } => apply_record(oracle, (client, serial)),
            EventCase::Ship { to } => ship_record(oracle, to),
            EventCase::Restart => restart_record(oracle),
            EventCase::Snapshot { to, at, last } => snapshot_record(oracle, (to, at, last)),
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

/// The record of the variant `Snapshot`.
fn snapshot_record(
    oracle: &Oracle,
    (to, at, last): (Int, Int, [Int; 2]),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Snapshot")),
        ("to", to.alpha(oracle)?),
        ("at", at.alpha(oracle)?),
        ("last", last.alpha(oracle)?),
    ]))
}
