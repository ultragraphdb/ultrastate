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
// Content:    sha256 63c391e8812f01e7652ee84db3146b6fb5303dd6ab4c4746357d0e8af210a209

//! The inverse of α of `BallotDecreeSet` (ParliamentCluster.tla:34): the set of its elements,
//! through `BallotDecreeSet::try_from_elements`.

use paxos_multi::BallotDecreeSet;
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
