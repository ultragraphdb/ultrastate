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
// Content:    sha256 14a40cf9693412a5d91d588cc00fd8f57c1962fe5c0a788cfb1e3ae4da52f3a9

//! The inverse of α of `Message` (VsrReplica.tla:69): the record of its tag and fields, through
//! the checked constructor of its tag.

use ultrastate_tla::Value;
use vsr::Message;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Message {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Message")? {
            "Prepare" => prepare_variant(value),
            "PrepareOk" => prepare_ok_variant(value),
            "Commit" => commit_variant(value),
            "StartViewChange" => start_view_change_variant(value),
            "DoViewChange" => do_view_change_variant(value),
            "StartView" => start_view_variant(value),
            "Recovery" => recovery_variant(value),
            "RecoveryResponse" => recovery_response_variant(value),
            _ => Err(DecodeError::new("Message", value, "a tag the type lacks")),
        }
    }
}

/// The variant `Prepare` of its record `value`, through `Message::prepare`.
fn prepare_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4] = record(value, "Message", ["tag", "to", "v", "op", "n", "k"])?;
    Message::prepare(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `PrepareOk` of its record `value`, through `Message::prepare_ok`.
fn prepare_ok_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3] = record(value, "Message", ["tag", "to", "v", "n", "i"])?;
    Message::prepare_ok(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `Commit` of its record `value`, through `Message::commit`.
fn commit_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "v", "k"])?;
    Message::commit(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `StartViewChange` of its record `value`, through `Message::start_view_change`.
fn start_view_change_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "v", "i"])?;
    Message::start_view_change(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `DoViewChange` of its record `value`, through `Message::do_view_change`.
fn do_view_change_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4, x5] =
        record(value, "Message", ["tag", "to", "v", "l", "vn", "k", "i"])?;
    Message::do_view_change(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        Decode::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
        i32::decode(&x5)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `StartView` of its record `value`, through `Message::start_view`.
fn start_view_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3] = record(value, "Message", ["tag", "to", "v", "l", "k"])?;
    Message::start_view(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        Decode::decode(&x2)?,
        i32::decode(&x3)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `Recovery` of its record `value`, through `Message::recovery`.
fn recovery_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "i", "x"])?;
    Message::recovery(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `RecoveryResponse` of its record `value`, through `Message::recovery_response`.
fn recovery_response_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4, x5] =
        record(value, "Message", ["tag", "to", "v", "x", "l", "k", "j"])?;
    Message::recovery_response(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        Decode::decode(&x3)?,
        i32::decode(&x4)?,
        i32::decode(&x5)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}
