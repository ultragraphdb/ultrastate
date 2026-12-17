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
// Content:    sha256 0891b319a8cb96fed5c3d2cccff28e17e0d0f4c78e37fcdf5965714d80690e3b

//! α of `Message` (RaftSessions.tla:43): the record of its tag and fields.

use raft_sessions::{Int, Message, MessageCase};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Message {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            MessageCase::Snapshot { to, at, last } => snapshot_record(oracle, (to, at, last)),
        }
    }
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
