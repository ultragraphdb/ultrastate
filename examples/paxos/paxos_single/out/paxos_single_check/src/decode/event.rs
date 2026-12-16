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
// Content:    sha256 d71b62557bbdd30ea9e32d29480dd2302a3761b51157c6dc45b2ae466fa14977

//! The inverse of α of `Event` (SynodPriest.tla:60): the record of its tag and fields, through the
//! checked constructor of its tag.

use paxos_single::Event;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for Event {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "Event")? {
            "TryNewBallot" => try_new_ballot_variant(value),
            "SendNextBallot" => send_next_ballot_variant(value),
            "SendBeginBallot" => send_begin_ballot_variant(value),
            "SendSuccess" => send_success_variant(value),
            "StartPolling" => start_polling_variant(value),
            "SendLastVote" => send_last_vote_variant(value),
            "SendVoted" => send_voted_variant(value),
            "Succeed" => succeed_variant(value),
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

/// The variant `SendNextBallot` of its record `value`, through `Event::send_next_ballot`.
fn send_next_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "to"])?;
    Event::send_next_ballot(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `SendBeginBallot` of its record `value`, through `Event::send_begin_ballot`.
fn send_begin_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "to"])?;
    Event::send_begin_ballot(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `SendSuccess` of its record `value`, through `Event::send_success`.
fn send_success_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "to"])?;
    Event::send_success(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `StartPolling` of its record `value`, through `Event::start_polling`.
fn start_polling_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1] = record(value, "Event", ["tag", "q", "d"])?;
    Event::start_polling(Decode::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `SendLastVote` of its record `value`, through `Event::send_last_vote`.
fn send_last_vote_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::send_last_vote())
}

/// The variant `SendVoted` of its record `value`, through `Event::send_voted`.
fn send_voted_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::send_voted())
}

/// The variant `Succeed` of its record `value`, through `Event::succeed`.
fn succeed_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::succeed())
}

/// The variant `Forget` of its record `value`, through `Event::forget`.
fn forget_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::forget())
}

/// The variant `NextBallot` of its record `value`, through `Event::next_ballot`.
fn next_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1] = record(value, "Event", ["tag", "to", "b"])?;
    Event::next_ballot(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `LastVote` of its record `value`, through `Event::last_vote`.
fn last_vote_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3, x4] =
        record(value, "Event", ["tag", "to", "b", "pst", "vbal", "vdec"])?;
    Event::last_vote(
        i32::decode(&x0)?,
        i32::decode(&x1)?,
        i32::decode(&x2)?,
        i32::decode(&x3)?,
        i32::decode(&x4)?,
    )
    .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `BeginBallot` of its record `value`, through `Event::begin_ballot`.
fn begin_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Event", ["tag", "to", "b", "d"])?;
    Event::begin_ballot(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Voted` of its record `value`, through `Event::voted`.
fn voted_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Event", ["tag", "to", "b", "pst"])?;
    Event::voted(i32::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}

/// The variant `Success` of its record `value`, through `Event::success`.
fn success_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1] = record(value, "Event", ["tag", "to", "d"])?;
    Event::success(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("Event", value, "a field outside its set"))
}
