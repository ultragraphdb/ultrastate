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
// Content:    sha256 8f803a41323db4198393538ac1acfa6d0a1c84d5c3b62a15f62a7339dfd59d70

//! The inverse of α of `MessageSet` (ParliamentCluster.tla:33): the set of its elements, through
//! `MessageSet::try_from_elements`.

use paxos_multi::{Message, MessageSet};
use ultrastate_tla::Value;

use super::elements;
use crate::{Decode, DecodeError};

impl Decode for MessageSet {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let elements = elements(value, "MessageSet")?
            .iter()
            .map(<Message as Decode>::decode)
            .collect::<Result<Vec<_>, _>>()?;
        MessageSet::try_from_elements(elements)
            .ok_or_else(|| DecodeError::new("MessageSet", value, "an element outside its set"))
    }
}
