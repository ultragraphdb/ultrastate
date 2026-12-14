// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 06:26:46 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 5f58f20cbbf8, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 5d44ab3362140802d9a0a92c817a4db6eb362b393f8ac5d6fd21ad56db62e63c

//! The inverse of α of `MessageSet` (SynodCluster.tla:17): the set of its elements, through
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
