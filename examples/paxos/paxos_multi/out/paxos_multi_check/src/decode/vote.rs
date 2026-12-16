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
// Content:    sha256 b78d8a812429021d548254afd7ea3eec2a0aba1e9b6a702066551429421374b5

//! The inverse of α of `Vote` (ParliamentLegislator.tla:47): its record, through `Vote::try_new`.

use paxos_multi::Vote;
use ultrastate_tla::Value;

use super::record;
use crate::{Decode, DecodeError};

impl Decode for Vote {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let [x0, x1] = record(value, "Vote", ["bal", "dec"])?;
        Vote::try_new(i32::decode(&x0)?, i32::decode(&x1)?)
            .ok_or_else(|| DecodeError::new("Vote", value, "a field outside its set"))
    }
}
