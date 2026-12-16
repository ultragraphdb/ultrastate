// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use paxos_single_scripted::ScriptError;
use ultrastate_tla::{LoadError, OracleError};

/// A load error becomes `Load`, an oracle error `Oracle`.
#[test]
fn errors_convert_into_their_variants() {
    let load = LoadError::Load("no such file".to_owned());
    assert_eq!(ScriptError::from(load.clone()), ScriptError::Load(load));
    let oracle = OracleError::Missing("Step".to_owned());
    assert_eq!(
        ScriptError::from(oracle.clone()),
        ScriptError::Oracle(oracle)
    );
}
