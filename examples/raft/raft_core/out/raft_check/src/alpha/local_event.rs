// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 61edc60d8331f15ce7c6630278bf0423e976ae11c29f5f871e7d7ad4c2ed8034

//! α of `LocalEvent` (RaftServer.tla:56): the record of its tag and fields.

use raft::{Int, LocalEvent, LocalEventCase};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for LocalEvent {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            LocalEventCase::Timeout => timeout_record(oracle),
            LocalEventCase::Restart => restart_record(oracle),
            LocalEventCase::ClientRequest { v } => client_request_record(oracle, v),
        }
    }
}

/// The record of the variant `Timeout`.
fn timeout_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Timeout"))]))
}

/// The record of the variant `Restart`.
fn restart_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Restart"))]))
}

/// The record of the variant `ClientRequest`.
fn client_request_record(oracle: &Oracle, v: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("ClientRequest")),
        ("v", v.alpha(oracle)?),
    ]))
}
