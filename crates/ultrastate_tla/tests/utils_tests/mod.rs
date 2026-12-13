// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;
use std::sync::OnceLock;

use ultrastate_tla::TlaModel;

/// The folder of the single-decree Synod specification.
pub fn synod_spec() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/paxos/paxos_simple/spec")
}

/// The fixture module or configuration `file`.
pub fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

/// The checked Synod model, `MCSynodCluster.cfg`: the one model this test process holds.
pub fn synod_model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&synod_spec().join("MCSynodCluster.cfg")).unwrap())
}
