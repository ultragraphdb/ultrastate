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
// Content:    sha256 5a89a9ccdd93f707c9d53809fdf890e1c7076df085c1fefd4c5d9bd64b6ce763

//! The inverse of α of `LocalEvent` (RaftReads.tla:46): the record of its tag and fields, through
//! the checked constructor of its tag.

use raft_reads::LocalEvent;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for LocalEvent {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "LocalEvent")? {
            "Raft" => raft_variant(value),
            "Ask" => ask_variant(value),
            "Restart" => restart_variant(value),
            _ => Err(DecodeError::new(
                "LocalEvent",
                value,
                "a tag the type lacks",
            )),
        }
    }
}

/// The variant `Raft` of its record `value`, through `LocalEvent::raft`.
fn raft_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0, x1] = record(value, "LocalEvent", ["tag", "term", "ready"])?;
    LocalEvent::raft(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("LocalEvent", value, "a field outside its set"))
}

/// The variant `Ask` of its record `value`, through `LocalEvent::ask`.
fn ask_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::ask())
}

/// The variant `Restart` of its record `value`, through `LocalEvent::restart`.
fn restart_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::restart())
}
