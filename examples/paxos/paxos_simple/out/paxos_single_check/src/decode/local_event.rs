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
// Content:    sha256 ae3dce417907be592811748fd569e26e69ba19316e4f9afca388b41313add36a

//! The inverse of α of `LocalEvent` (SynodPriest.tla:54): the record of its tag and fields.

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

/// The variant `TryNewBallot` of its record `value`.
fn try_new_ballot_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "b"])?;
    Ok(LocalEvent::TryNewBallot {
        b: Decode::decode(&x0)?,
    })
}

/// The variant `SendNextBallot` of its record `value`.
fn send_next_ballot_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "to"])?;
    Ok(LocalEvent::SendNextBallot {
        to: Decode::decode(&x0)?,
    })
}

/// The variant `SendBeginBallot` of its record `value`.
fn send_begin_ballot_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "to"])?;
    Ok(LocalEvent::SendBeginBallot {
        to: Decode::decode(&x0)?,
    })
}

/// The variant `SendSuccess` of its record `value`.
fn send_success_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0] = record(value, "LocalEvent", ["tag", "to"])?;
    Ok(LocalEvent::SendSuccess {
        to: Decode::decode(&x0)?,
    })
}

/// The variant `StartPolling` of its record `value`.
fn start_polling_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0, x1] = record(value, "LocalEvent", ["tag", "q", "d"])?;
    Ok(LocalEvent::StartPolling {
        q: Decode::decode(&x0)?,
        d: Decode::decode(&x1)?,
    })
}

/// The variant `SendLastVote` of its record `value`.
fn send_last_vote_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::SendLastVote)
}

/// The variant `SendVoted` of its record `value`.
fn send_voted_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::SendVoted)
}

/// The variant `Succeed` of its record `value`.
fn succeed_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::Succeed)
}

/// The variant `Forget` of its record `value`.
fn forget_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::Forget)
}
