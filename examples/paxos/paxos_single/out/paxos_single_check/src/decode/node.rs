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
// Content:    sha256 c35db414f859a2d1e0e2a628b72b9d73068638d0205f15b20b212d80faca2386

//! The inverse of α of `Node` (SynodPriest.tla:38): its record, through `Node::try_new`.

use paxos_single::Node;
use ultrastate_tla::Value;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for Node {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10] = record(
            value,
            "Node",
            [
                "me",
                "outcome",
                "lastTried",
                "prevBal",
                "prevDec",
                "nextBal",
                "status",
                "prevVotes",
                "quorum",
                "voters",
                "decree",
            ],
        )?;
        Node::try_new(
            i32::decode(&x0)?,
            i32::decode(&x1)?,
            i32::decode(&x2)?,
            i32::decode(&x3)?,
            i32::decode(&x4)?,
            i32::decode(&x5)?,
            Decode::decode(&x6)?,
            Decode::decode(&x7)?,
            Decode::decode(&x8)?,
            Decode::decode(&x9)?,
            i32::decode(&x10)?,
        )
        .ok_or_else(|| DecodeError::new("Node", value, "a field outside its set"))
    }
}
