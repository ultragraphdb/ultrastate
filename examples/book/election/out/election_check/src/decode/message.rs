// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 729d1b318c4a894ba3587515070b50f78355950560bf85dc1ac942773d1551fe

//! The inverse of α of `Message` (ElectionNode.tla:30): the record of its tag and fields, through
//! the checked constructor of its tag.

use election::Message;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Message {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Message")? {
            "Ask" => ask_variant(value),
            "Grant" => grant_variant(value),
            _ => Err(DecodeError::new("Message", value, "a tag the type lacks")),
        }
    }
}

/// The variant `Ask` of its record `value`, through `Message::ask`.
fn ask_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1] = record(value, "Message", ["tag", "to", "from"])?;
    Message::ask(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `Grant` of its record `value`, through `Message::grant`.
fn grant_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1] = record(value, "Message", ["tag", "to", "from"])?;
    Message::grant(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}
