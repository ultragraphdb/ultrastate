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
// Content:    sha256 383cf8d60ca0052dff8de57440973c184e23ac39d8484ec2b18b6d4ceea986ff

//! The inverse of α of `LocalEvent` (SynodPriest.tla:54): the record of its tag and fields,
//! through the checked constructor of its tag.

use paxos_single::LocalEvent;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for LocalEvent {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "LocalEvent")? {
            "TryNewBallot" => try_new_ballot_variant(value),
            "SendNextBallot" => send_next_ballot_variant(value),
            "SendBeginBallot" => send_begin_ballot_variant(value),
            "SendSuccess" => send_success_variant(value),
            "StartPolling" => start_polling_variant(value),
            "SendLastVote" => send_last_vote_variant(value),
            "SendVoted" => send_voted_variant(value),
            "Succeed" => succeed_variant(value),
            "Forget" => forget_variant(value),
            _ => Err(DecodeError::new(
                "LocalEvent",
                value,
                "a tag the type lacks",
            )),
        }
    }
}

/// The variant `TryNewBallot` of its record `value`, through `LocalEvent::try_new_ballot`.
fn try_new_ballot_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "b"])?;
    LocalEvent::try_new_ballot(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("LocalEvent", value, "a field outside its set"))
}

/// The variant `SendNextBallot` of its record `value`, through `LocalEvent::send_next_ballot`.
fn send_next_ballot_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "to"])?;
    LocalEvent::send_next_ballot(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("LocalEvent", value, "a field outside its set"))
}

/// The variant `SendBeginBallot` of its record `value`, through `LocalEvent::send_begin_ballot`.
fn send_begin_ballot_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "to"])?;
    LocalEvent::send_begin_ballot(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("LocalEvent", value, "a field outside its set"))
}

/// The variant `SendSuccess` of its record `value`, through `LocalEvent::send_success`.
fn send_success_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "to"])?;
    LocalEvent::send_success(i32::decode(&x0)?)
        .ok_or_else(|| DecodeError::new("LocalEvent", value, "a field outside its set"))
}

/// The variant `StartPolling` of its record `value`, through `LocalEvent::start_polling`.
fn start_polling_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0, x1] = record(value, "LocalEvent", ["tag", "q", "d"])?;
    LocalEvent::start_polling(Decode::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("LocalEvent", value, "a field outside its set"))
}

/// The variant `SendLastVote` of its record `value`, through `LocalEvent::send_last_vote`.
fn send_last_vote_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::send_last_vote())
}

/// The variant `SendVoted` of its record `value`, through `LocalEvent::send_voted`.
fn send_voted_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::send_voted())
}

/// The variant `Succeed` of its record `value`, through `LocalEvent::succeed`.
fn succeed_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::succeed())
}

/// The variant `Forget` of its record `value`, through `LocalEvent::forget`.
fn forget_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::forget())
}
