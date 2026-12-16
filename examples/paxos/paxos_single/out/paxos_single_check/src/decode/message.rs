// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 e7ef3b91c52517f2630458d913d803d6c565d24bea4e957747cb748066d81a0a

//! The inverse of α of `Message` (SynodPriest.tla:46): the record of its tag and fields, through
//! the checked constructor of its tag.

use paxos_single::Message;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Message {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Message")? {
            "NextBallot" => next_ballot_variant(value),
            "LastVote" => last_vote_variant(value),
            "BeginBallot" => begin_ballot_variant(value),
            "Voted" => voted_variant(value),
            "Success" => success_variant(value),
            _ => Err(DecodeError::new("Message", value, "a tag the type lacks")),
        }
    }
}

/// The variant `NextBallot` of its record `value`, through `Message::next_ballot`.
fn next_ballot_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1] = record(value, "Message", ["tag", "to", "b"])?;
    Message::next_ballot(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `LastVote` of its record `value`, through `Message::last_vote`.
fn last_vote_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4] =
        record(value, "Message", ["tag", "to", "b", "pst", "vbal", "vdec"])?;
    Message::last_vote(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `BeginBallot` of its record `value`, through `Message::begin_ballot`.
fn begin_ballot_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "b", "d"])?;
    Message::begin_ballot(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `Voted` of its record `value`, through `Message::voted`.
fn voted_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "b", "pst"])?;
    Message::voted(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `Success` of its record `value`, through `Message::success`.
fn success_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1] = record(value, "Message", ["tag", "to", "d"])?;
    Message::success(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}
