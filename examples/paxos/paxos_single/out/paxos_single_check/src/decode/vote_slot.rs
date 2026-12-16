// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 11:22:07 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 607914a273f0, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 3a4339b928710da97553b9766d7c5887dfe43293fa7a5747f530538e7892149e

//! The inverse of α of `VoteSlot` (SynodPriest.tla:36): its record, through `VoteSlot::try_new`.

use paxos_single::VoteSlot;
use ultrastate_tla::Value;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for VoteSlot {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1, x2] = record(value, "VoteSlot", ["got", "bal", "dec"])?;
        VoteSlot::try_new(Decode::decode(&x0)?, i32::decode(&x1)?, i32::decode(&x2)?)
            .ok_or_else(|| DecodeError::new("VoteSlot", value, "a field outside its set"))
    }
}
