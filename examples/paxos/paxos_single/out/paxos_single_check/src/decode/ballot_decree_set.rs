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
// Content:    sha256 eb5585d59b2575fd55c223dcfd22303308664b418705e6f96098bd8c19589aef

//! The inverse of α of `BallotDecreeSet` (SynodCluster.tla:24): the set of its elements, through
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
