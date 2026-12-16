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
// Content:    sha256 20db34b3d3ae92379b68d8b72fe385a015d17655818a5b291cc53ebb968b8a95

//! The inverse of α of `MessageSeq3` (ParliamentLegislator.tla:79): the sequence of its items,
//! through `MessageSeq3::try_from_items`.

use paxos_multi::{Message, MessageSeq3};
use ultrastate_tla::Value;

use super::items;
use crate::{Decode, DecodeError};

impl Decode for MessageSeq3 {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let items = items(value, "MessageSeq3")?
            .iter()
            .map(<Message as Decode>::decode)
            .collect::<Result<Vec<_>, _>>()?;
        MessageSeq3::try_from_items(items).ok_or_else(|| {
            DecodeError::new(
                "MessageSeq3",
                value,
                "more items than it holds or one outside its set",
            )
        })
    }
}
