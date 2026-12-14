// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 06:26:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 5f58f20cbbf8, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 36077f8a955f55696fcd89ae59da17d6ff420a77f73fa9c3bf9d80c46e6c99cd

//! The inverse of α of `BallotDecreeSet` (SynodCluster.tla:17): the set of its elements, through
//! `BallotDecreeSet::try_from_elements`.

use paxos_single::BallotDecreeSet;
use ultrastate_tla::Value;

use super::{elements, tuple};
use crate::{Decode, DecodeError};

impl Decode for BallotDecreeSet {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let elements = elements(value, "BallotDecreeSet")?
            .iter()
            .map(|x| -> Result<_, DecodeError> {
                let [x0, x1] = tuple(x, "BallotDecreeSet")?;
                Ok((i32::decode(&x0)?, i32::decode(&x1)?))
            })
            .collect::<Result<Vec<_>, _>>()?;
        BallotDecreeSet::try_from_elements(elements)
            .ok_or_else(|| DecodeError::new("BallotDecreeSet", value, "an element outside its set"))
    }
}
