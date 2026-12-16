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
// Content:    sha256 4fe55fa8e08c0a4ad74410e296baf001b6efd96a5a80b3e1128024422aa96653

//! The inverse of α of `MessageSet` (SynodCluster.tla:23): the set of its elements, through
//! `MessageSet::try_from_elements`.

use paxos_single::{Message, MessageSet};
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
