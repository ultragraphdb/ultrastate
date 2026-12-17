// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 759593873e48c37149a815be06f7a8188bc9e9c161cf7b4a5a00158ac01eeda7

//! α of `LocalEvent` (RaftTransfer.tla:45): the record of its tag and fields.

use raft_transfer::{Int, LocalEvent, LocalEventCase};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for LocalEvent {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            LocalEventCase::Raft { term, leads } => raft_record(oracle, (term, leads)),
            LocalEventCase::Transfer { server } => transfer_record(oracle, server),
            LocalEventCase::Holds { server } => holds_record(oracle, server),
            LocalEventCase::Abort => abort_record(oracle),
            LocalEventCase::Restart => restart_record(oracle),
        }
    }
}

/// The record of the variant `Raft`.
fn raft_record(oracle: &Oracle, (term, leads): (Int, bool)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Raft")),
        ("term", term.alpha(oracle)?),
        ("leads", leads.alpha(oracle)?),
    ]))
}

/// The record of the variant `Transfer`.
fn transfer_record(oracle: &Oracle, server: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Transfer")),
        ("server", server.alpha(oracle)?),
    ]))
}

/// The record of the variant `Holds`.
fn holds_record(oracle: &Oracle, server: Int) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Holds")),
        ("server", server.alpha(oracle)?),
    ]))
}

/// The record of the variant `Abort`.
fn abort_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Abort"))]))
}

/// The record of the variant `Restart`.
fn restart_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Restart"))]))
}
