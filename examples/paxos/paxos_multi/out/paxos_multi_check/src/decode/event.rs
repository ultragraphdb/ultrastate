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
// Content:    sha256 c7c09efa55c4701b11f24bd0dc6a954b5f85771e1b1ffa8dba77db888f41bea9

//! The inverse of α of `Event` (ParliamentLegislator.tla:76): the record of its tag and fields,
//! through the checked constructor of its tag.

use paxos_multi::Event;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Event {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Event")? {
            "TryNewBallot" => try_new_ballot_variant(value),
            "Propose" => propose_variant(value),
            "Forget" => forget_variant(value),
            "NextBallot" => next_ballot_variant(value),
            "LastVote" => last_vote_variant(value),
            "BeginBallot" => begin_ballot_variant(value),
            "Voted" => voted_variant(value),
            "Success" => success_variant(value),
            _ => Err(DecodeError::new("Event", value, "a tag the type lacks")),
        }
    }
}

/// The variant `TryNewBallot` of its record `value`, through `Event::try_new_ballot`.
fn try_new_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "b"])?;
    Event::try_new_ballot(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Propose` of its record `value`, through `Event::propose`.
fn propose_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1] = record(value, "Event", ["tag", "num", "d"])?;
    Event::propose(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Forget` of its record `value`, through `Event::forget`.
fn forget_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::forget())
}

/// The variant `NextBallot` of its record `value`, through `Event::next_ballot`.
fn next_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Event", ["tag", "to", "b", "n"])?;
    Event::next_ballot(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `LastVote` of its record `value`, through `Event::last_vote`.
fn last_vote_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3, x4] =
        record(value, "Event", ["tag", "to", "b", "pst", "vote", "known"])?;
    Event::last_vote(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        Decode::decode(&x3)?,
        Decode::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `BeginBallot` of its record `value`, through `Event::begin_ballot`.
fn begin_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3, x4] = record(value, "Event", ["tag", "to", "b", "q", "num", "d"])?;
    Event::begin_ballot(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        Decode::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Voted` of its record `value`, through `Event::voted`.
fn voted_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3] = record(value, "Event", ["tag", "to", "b", "num", "pst"])?;
    Event::voted(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Success` of its record `value`, through `Event::success`.
fn success_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Event", ["tag", "to", "num", "d"])?;
    Event::success(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}
