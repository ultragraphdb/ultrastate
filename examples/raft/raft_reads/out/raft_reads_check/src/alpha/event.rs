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
// Content:    sha256 af7a582a746b5d14d4050bca3f63f312a7bd1c79da27b1ebb93b4a7d6c9549ff

//! α of `Event` (RaftReads.tla:47): the record of its tag and fields.

use raft_reads::{Event, EventCase, Int};
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Event {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        match self.case() {
            EventCase::Raft { term, ready } => raft_record(oracle, (term, ready)),
            EventCase::Ask => ask_record(oracle),
            EventCase::Restart => restart_record(oracle),
            EventCase::Check {
                to,
                from,
                term,
                read,
            } => check_record(oracle, (to, from, term, read)),
            EventCase::Answer {
                to,
                from,
                term,
                read,
            } => answer_record(oracle, (to, from, term, read)),
        }
    }
}

/// The record of the variant `Raft`.
fn raft_record(oracle: &Oracle, (term, ready): (Int, Int)) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![
        ("tag", oracle.string("Raft")),
        ("term", term.alpha(oracle)?),
        ("ready", ready.alpha(oracle)?),
    ]))
}

/// The record of the variant `Ask`.
fn ask_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Ask"))]))
}

/// The record of the variant `Restart`.
fn restart_record(oracle: &Oracle) -> Result<Value, OracleError> {
    Ok(oracle.record(vec![("tag", oracle.string("Restart"))]))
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
