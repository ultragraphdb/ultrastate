// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 74c122ef5f087410ec4675a8e0504d2d3e17998a6a25577918f2444c3b1f14c8

//! The inverse of α of `LocalEvent` (VsrReplica.tla:82): the record of its tag and fields, through
//! the checked constructor of its tag.

use ultrastate_tla::Value;
use vsr::LocalEvent;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for LocalEvent {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "LocalEvent")? {
            "ClientRequest" => client_request_variant(value),
            "Timeout" => timeout_variant(value),
            "SendCommit" => send_commit_variant(value),
            "SendDoViewChange" => send_do_view_change_variant(value),
            "Crash" => crash_variant(value),
            _ => Err(DecodeError::new(
                "LocalEvent",
                value,
                "a tag the type lacks",
            )),
        }
    }
}

/// The variant `ClientRequest` of its record `value`, through `LocalEvent::client_request`.
fn client_request_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "op"])?;
    LocalEvent::client_request(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("LocalEvent", value, "a field outside its set"))
}

/// The variant `Timeout` of its record `value`, through `LocalEvent::timeout`.
fn timeout_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::timeout())
}

/// The variant `SendCommit` of its record `value`, through `LocalEvent::send_commit`.
fn send_commit_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::send_commit())
}

/// The variant `SendDoViewChange` of its record `value`, through `LocalEvent::send_do_view_change`.
fn send_do_view_change_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::send_do_view_change())
}

/// The variant `Crash` of its record `value`, through `LocalEvent::crash`.
fn crash_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::crash())
}
