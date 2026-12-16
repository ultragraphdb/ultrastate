// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 05d4064c7cd6a947d76f04fc7c4eaaf18ca26fbc5dd028ad2ad7f9e4ab3e215e

//! The inverse of α of `LocalEvent` (ParliamentLegislator.tla:71): the record of its tag and
//! fields, through the checked constructor of its tag.

use paxos_multi::LocalEvent;
use ultrastate_tla::Value;

use super::{record, tag};
use crate::{Decode, DecodeError};

impl Decode for LocalEvent {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match tag(value, "LocalEvent")? {
            "TryNewBallot" => try_new_ballot_variant(value),
            "Propose" => propose_variant(value),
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

/// The variant `Propose` of its record `value`, through `LocalEvent::propose`.
fn propose_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_, x0, x1] = record(value, "LocalEvent", ["tag", "num", "d"])?;
    LocalEvent::propose(i32::decode(&x0)?, i32::decode(&x1)?)
        .ok_or_else(|| DecodeError::new("LocalEvent", value, "a field outside its set"))
}

/// The variant `Forget` of its record `value`, through `LocalEvent::forget`.
fn forget_variant(value: &Value) -> Result<LocalEvent, DecodeError> {
    let [_] = record(value, "LocalEvent", ["tag"])?;
    Ok(LocalEvent::forget())
}
