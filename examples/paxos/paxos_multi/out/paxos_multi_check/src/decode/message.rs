// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 1666ccfbb5e8cdd5edd0ffab871d4b50193b38be266cc5b77358cbef3eef7e29

//! The inverse of α of `Message` (ParliamentLegislator.tla:61): the record of its tag and fields,
//! through the checked constructor of its tag.

use paxos_multi::Message;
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
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "b", "n"])?;
    Message::next_ballot(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `LastVote` of its record `value`, through `Message::last_vote`.
fn last_vote_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4] =
        record(value, "Message", ["tag", "to", "b", "pst", "vote", "known"])?;
    Message::last_vote(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        Decode::decode(&x3)?,
        Decode::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `BeginBallot` of its record `value`, through `Message::begin_ballot`.
fn begin_ballot_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3, x4] = record(value, "Message", ["tag", "to", "b", "q", "num", "d"])?;
    Message::begin_ballot(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        Decode::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `Voted` of its record `value`, through `Message::voted`.
fn voted_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2, x3] = record(value, "Message", ["tag", "to", "b", "num", "pst"])?;
    Message::voted(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
    )
    .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}

/// The variant `Success` of its record `value`, through `Message::success`.
fn success_variant(value: &Value) -> Result<Message, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Message", ["tag", "to", "num", "d"])?;
    Message::success(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Message", value, "a field outside its set"))
}
