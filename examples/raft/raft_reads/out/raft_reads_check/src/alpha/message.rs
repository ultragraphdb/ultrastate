// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 e061fa295b68cda7ec25db15db7eeab2ba63ac3f2382db72d9b5e39f251e1a80

//! α of `Message` (RaftReads.tla:43): the record of its tag and fields.

use raft_reads::{Int, Message, MessageCase};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Message {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            MessageCase::Check {
                to,
                from,
                term,
                read,
            } => check_record(oracle, (to, from, term, read)),
            MessageCase::Answer {
                to,
                from,
                term,
                read,
            } => answer_record(oracle, (to, from, term, read)),
        }
    }
}

/// The record of the variant `Check`.
fn check_record(
    oracle: &Oracle,
    (to, from, term, read): (Int, Int, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Check")),
        ("to", to.alpha(oracle)?),
        ("from", from.alpha(oracle)?),
        ("term", term.alpha(oracle)?),
        ("read", read.alpha(oracle)?),
    ]))
}

/// The record of the variant `Answer`.
fn answer_record(
    oracle: &Oracle,
    (to, from, term, read): (Int, Int, Int, Int),
) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Answer")),
        ("to", to.alpha(oracle)?),
        ("from", from.alpha(oracle)?),
        ("term", term.alpha(oracle)?),
        ("read", read.alpha(oracle)?),
    ]))
}
