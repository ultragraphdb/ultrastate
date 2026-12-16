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
// Content:    sha256 86001dd8ba2fe241e2fe626634058de5ee0bc7eefebde7e93bb63097c9b6bb36

//! The inverse of α of `Node` (ParliamentLegislator.tla:50): its record, through `Node::try_new`.

use paxos_multi::Node;
use ultrastate_tla::Value;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for Node {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11] = record(
            value,
            "Node",
            [
                "me",
                "outcome",
                "lastTried",
                "nextBal",
                "prevBal",
                "prevDec",
                "status",
                "senders",
                "maxVote",
                "quorum",
                "decree",
                "voters",
            ],
        )?;
        Node::try_new(
            i32::decode(&x0)?,
            Decode::decode(&x1)?,
            i32::decode(&x2)?,
            i32::decode(&x3)?,
            Decode::decode(&x4)?,
            Decode::decode(&x5)?,
            Decode::decode(&x6)?,
            Decode::decode(&x7)?,
            Decode::decode(&x8)?,
            Decode::decode(&x9)?,
            Decode::decode(&x10)?,
            Decode::decode(&x11)?,
        )
        .ok_or_else(|| DecodeError::new("Node", value, "a field outside its set"))
    }
}
