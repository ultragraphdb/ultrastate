// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 06:38:22 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 5f58f20cbbf8, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 a25cbf9cf2730ddd4c7ddfe1110c01d0ce858614ff0ac599731ea448f7ea97db

//! The inverse of α of `Message` (SynodPriest.tla:46): the record of its tag and fields.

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

/// The variant `NextBallot` of its record `value`.
fn next_ballot_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1] = record(value, "Message", ["tag", "to", "b"])?;
    Ok(Message::NextBallot {
        to: Decode::decode(&x0)?,
        b: Decode::decode(&x1)?,
    })
}

/// The variant `LastVote` of its record `value`.
fn last_vote_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4] =
        record(value, "Message", ["tag", "to", "b", "pst", "vbal", "vdec"])?;
    Ok(Message::LastVote {
        to: Decode::decode(&x0)?,
        b: Decode::decode(&x1)?,
        pst: Decode::decode(&x2)?,
        vbal: Decode::decode(&x3)?,
        vdec: Decode::decode(&x4)?,
    })
}

/// The variant `BeginBallot` of its record `value`.
fn begin_ballot_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "b", "d"])?;
    Ok(Message::BeginBallot {
        to: Decode::decode(&x0)?,
        b: Decode::decode(&x1)?,
        d: Decode::decode(&x2)?,
    })
}

/// The variant `Voted` of its record `value`.
fn voted_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "b", "pst"])?;
    Ok(Message::Voted {
        to: Decode::decode(&x0)?,
        b: Decode::decode(&x1)?,
        pst: Decode::decode(&x2)?,
    })
}

/// The variant `Success` of its record `value`.
fn success_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1] = record(value, "Message", ["tag", "to", "d"])?;
    Ok(Message::Success {
        to: Decode::decode(&x0)?,
        d: Decode::decode(&x1)?,
    })
}
