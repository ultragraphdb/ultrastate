// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A process of its own: it loads one model, then is refused a second, and a reload of the first
//! once its files change.

use std::path::{Path, PathBuf};

use ultrastate_tla::{LoadError, TlaModel};

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

#[test]
fn a_process_holds_one_model() {
    // A failed load holds nothing, and carries tla-rs's message.
    let Err(LoadError::Load(missing)) = TlaModel::load(&fixture("Missing.cfg")) else {
        panic!("Missing.cfg loaded")
    };
    assert!(missing.starts_with(&fixture("Missing.cfg").display().to_string()));
    let Err(LoadError::Bind(unbound)) = TlaModel::load(&fixture("Unbound.cfg")) else {
        panic!("Unbound.cfg bound")
    };
    assert!(unbound.contains("Limit"), "{unbound}");
    assert!(!unbound.contains("ConfigError"), "{unbound}");
    // A copy of the model Counter in a folder of its own, whose module changes below.
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("process_guard");
    std::fs::create_dir_all(&folder).unwrap();
    for file in ["Counter.tla", "Counter.cfg"] {
        let _bytes = std::fs::copy(fixture(file), folder.join(file)).unwrap();
    }
    let config = folder.join("Counter.cfg");
    let counter = TlaModel::load(&config).unwrap();
    assert_eq!(
        counter.constant("Limit").map(|limit| limit.value()),
        Some("2")
    );
    let again = TlaModel::load(&config).unwrap();
    assert!(
        std::ptr::eq(again.module().spec(), counter.module().spec()),
        "the held model loads again as a clone, read once"
    );
    let Err(second) = TlaModel::load(&fixture("Untyped.cfg")) else {
        panic!("a second model loaded")
    };
    let LoadError::SecondModel { held, requested } = second else {
        panic!("{second}")
    };
    assert!(held.ends_with("Counter.cfg") && requested.ends_with("Untyped.cfg"));
    let module = config.with_extension("tla");
    let mut text = std::fs::read_to_string(&module).unwrap();
    text = text.replace("====", "Other == 1\n====");
    std::fs::write(&module, text).unwrap();
    let Err(changed) = TlaModel::load(&config) else {
        panic!("a changed model loaded")
    };
    assert!(matches!(&changed, LoadError::Changed(model) if model.ends_with("Counter.cfg")));
}
