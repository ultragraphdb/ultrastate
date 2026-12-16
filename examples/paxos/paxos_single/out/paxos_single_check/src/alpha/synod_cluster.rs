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
// Content:    sha256 8812fde5e97c97dfb9efa33aa97052936688d1e9442c39ebb3f1a54daa666aef

//! α of `SynodCluster`, the state of `SynodCluster.tla`: α of `nodes`, `net`, `votes`, in the
//! order the specification declares them, and whether α's inverse gives each back.

use std::sync::Arc;

use paxos_single::SynodCluster;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::{Alpha, AlphaState, Decode, DecodeError};

impl AlphaState for SynodCluster {
    fn alpha_state(&self, oracle: &Oracle) -> Result<Arc<[Value]>, OracleError> {
        Ok(Arc::from(vec![
            self.nodes().alpha(oracle)?,
            self.net().alpha(oracle)?,
            self.votes().alpha(oracle)?,
        ]))
    }

    fn state_decoded_from(&self, state: &[Value]) -> Result<bool, DecodeError> {
        let [v0, v1, v2] = state else {
            return Ok(false);
        };
        Ok(self.nodes().decoded_from(v0)?
            && self.net().decoded_from(v1)?
            && self.votes().decoded_from(v2)?)
    }
}
