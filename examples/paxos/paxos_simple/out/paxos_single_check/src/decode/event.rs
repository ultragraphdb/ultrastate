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
// Content:    sha256 e4f8aea91c9c328083da8e4e6a4800cd4fd6f747b37509b6cd3de28bb9769951

//! The inverse of α of `Event` (SynodPriest.tla:60): the record of its tag and fields.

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

/// The variant `TryNewBallot` of its record `value`.
fn try_new_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "b"])?;
    Ok(Event::TryNewBallot {
        b: Decode::decode(&x0)?,
    })
}

/// The variant `SendNextBallot` of its record `value`.
fn send_next_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "to"])?;
    Ok(Event::SendNextBallot {
        to: Decode::decode(&x0)?,
    })
}

/// The variant `SendBeginBallot` of its record `value`.
fn send_begin_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "to"])?;
    Ok(Event::SendBeginBallot {
        to: Decode::decode(&x0)?,
    })
}

/// The variant `SendSuccess` of its record `value`.
fn send_success_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0] = record(value, "Event", ["tag", "to"])?;
    Ok(Event::SendSuccess {
        to: Decode::decode(&x0)?,
    })
}

/// The variant `StartPolling` of its record `value`.
fn start_polling_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1] = record(value, "Event", ["tag", "q", "d"])?;
    Ok(Event::StartPolling {
        q: Decode::decode(&x0)?,
        d: Decode::decode(&x1)?,
    })
}

/// The variant `SendLastVote` of its record `value`.
fn send_last_vote_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::SendLastVote)
}

/// The variant `SendVoted` of its record `value`.
fn send_voted_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::SendVoted)
}

/// The variant `Succeed` of its record `value`.
fn succeed_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::Succeed)
}

/// The variant `Forget` of its record `value`.
fn forget_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_] = record(value, "Event", ["tag"])?;
    Ok(Event::Forget)
}

/// The variant `NextBallot` of its record `value`.
fn next_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1] = record(value, "Event", ["tag", "to", "b"])?;
    Ok(Event::NextBallot {
        to: Decode::decode(&x0)?,
        b: Decode::decode(&x1)?,
    })
}

/// The variant `LastVote` of its record `value`.
fn last_vote_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2, x3, x4] =
        record(value, "Event", ["tag", "to", "b", "pst", "vbal", "vdec"])?;
    Ok(Event::LastVote {
        to: Decode::decode(&x0)?,
        b: Decode::decode(&x1)?,
        pst: Decode::decode(&x2)?,
        vbal: Decode::decode(&x3)?,
        vdec: Decode::decode(&x4)?,
    })
}

/// The variant `BeginBallot` of its record `value`.
fn begin_ballot_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Event", ["tag", "to", "b", "d"])?;
    Ok(Event::BeginBallot {
        to: Decode::decode(&x0)?,
        b: Decode::decode(&x1)?,
        d: Decode::decode(&x2)?,
    })
}

/// The variant `Voted` of its record `value`.
fn voted_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1, x2] = record(value, "Event", ["tag", "to", "b", "pst"])?;
    Ok(Event::Voted {
        to: Decode::decode(&x0)?,
        b: Decode::decode(&x1)?,
        pst: Decode::decode(&x2)?,
    })
}

/// The variant `Success` of its record `value`.
fn success_variant(value: &Value) -> Result<Event, DecodeError> {
    let [_, x0, x1] = record(value, "Event", ["tag", "to", "d"])?;
    Ok(Event::Success {
        to: Decode::decode(&x0)?,
        d: Decode::decode(&x1)?,
    })
}
