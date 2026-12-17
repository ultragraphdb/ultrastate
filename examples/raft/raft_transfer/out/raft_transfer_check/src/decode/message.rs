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
// Content:    sha256 756ba7718150898c6f51b5f80e7f1f5e245a4035d811cb9fee9d18ae9dee1af5

//! The inverse of α of `Message` (RaftTransfer.tla:43): the record of its tag and fields, through
//! the checked constructor of its tag.

use raft_transfer::Message;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Message {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Message")? {
            "TimeoutNow" => timeout_now_variant(value),
            _ => Err(DecodeError::new("Message", value, "a tag the type lacks")),
        }
    }
}

/// The variant `TimeoutNow` of its record `value`, through `Message::timeout_now`.
fn timeout_now_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1] = record(value, "Message", ["tag", "to", "term"])?;
    Message::timeout_now(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}
