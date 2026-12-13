// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The model of the typing cases, and what typing its definitions gives.

use std::path::PathBuf;
use std::sync::OnceLock;

use ultrastate_tla::{Refusal, TlaModel, TlaType};

/// The model of the typing cases.
pub fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    let config = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/TypingCases.cfg");
    MODEL.get_or_init(|| TlaModel::load(&config).unwrap())
}

/// The type of the definition `name`.
pub fn type_of(name: &str) -> TlaType {
    model().type_of(name).unwrap()
}

/// The refusal typing the definition `name` gives, and the line it stands at.
pub fn refusal(name: &str) -> (Refusal, Option<usize>) {
    let error = model().type_of(name).unwrap_err();
    let line = error.location().map(|location| location.line());
    (error.refusal().clone(), line)
}

/// What typing the definition `name` gives no type for.
pub fn unsupported(name: &str) -> String {
    let (Refusal::UnsupportedType(what), _) = refusal(name) else {
        panic!("{name}")
    };
    what
}
