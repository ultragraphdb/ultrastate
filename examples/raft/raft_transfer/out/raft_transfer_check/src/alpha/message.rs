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
// Content:    sha256 1716dd1fe3dd9b654a36e7e4122388d3191631d663ed84cd73fb02fb6a9d1135

//! α of `Message` (RaftTransfer.tla:43): the record of its tag and fields.

use raft_transfer::{Int, Message, MessageCase};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Message {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            MessageCase::TimeoutNow { to, term } => timeout_now_record(oracle, (to, term)),
        }
    }
}

/// The record of the variant `TimeoutNow`.
fn timeout_now_record(oracle: &Oracle, (to, term): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("TimeoutNow")),
        ("to", to.alpha(oracle)?),
        ("term", term.alpha(oracle)?),
    ]))
}
