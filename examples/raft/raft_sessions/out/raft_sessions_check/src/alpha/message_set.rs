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
// Content:    sha256 3961f6b9f64f96f6b10fa38374317ff948beb598f8acd2a6b8144d8f2d1fef90

//! α of `MessageSet` (RaftSessionsCluster.tla:30): the set of its elements.

use raft_sessions::MessageSet;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for MessageSet {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let elements = self
            .iter()
            .map(|x| x.alpha(oracle))
            .collect::<Result<Vec<_>, _>>()?;
        oracle.set(elements)
    }
}
