// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A process of its own: it loads one model, then is refused a second.

use std::path::PathBuf;

use ultrastate_tla::{LoadError, TlaModel};

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

#[test]
fn a_process_holds_one_model() {
    // A failed load holds nothing.
    assert!(matches!(
        TlaModel::load(&fixture("Missing.cfg")),
        Err(LoadError::Load(_))
    ));
    assert!(matches!(
        TlaModel::load(&fixture("Unbound.cfg")),
        Err(LoadError::Bind(_))
    ));
    let counter = TlaModel::load(&fixture("Counter.cfg")).unwrap();
    assert_eq!(
        counter.constant("Limit").map(|limit| limit.value()),
        Some("2")
    );
    assert!(
        TlaModel::load(&fixture("Counter.cfg")).is_ok(),
        "the held model loads again"
    );
    let Err(error) = TlaModel::load(&fixture("Untyped.cfg")) else {
        panic!("a second model loaded")
    };
    let LoadError::SecondModel { held, requested } = error else {
        panic!("{error}")
    };
    assert!(held.ends_with("Counter.cfg") && requested.ends_with("Untyped.cfg"));
}
