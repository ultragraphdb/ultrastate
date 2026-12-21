// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::LoadError;

#[test]
fn each_error_names_its_cause() {
    let load = LoadError::Load("no module X".to_owned());
    let bind = LoadError::Bind("N is unbound".to_owned());
    let paths = LoadError::Paths("config.path: `lib` is missing".to_owned());
    let second = LoadError::SecondModel {
        held: "A.cfg".to_owned(),
        requested: "B.cfg".to_owned(),
    };
    assert_eq!(
        load.to_string(),
        "tla-rs could not load the specification: no module X"
    );
    assert_eq!(
        bind.to_string(),
        "tla-rs could not bind the constants: N is unbound"
    );
    assert_eq!(
        paths.to_string(),
        "the specification's folders are not known: config.path: `lib` is missing"
    );
    assert_eq!(
        second.to_string(),
        "the process holds the model A.cfg; B.cfg needs a process of its own"
    );
    let sizes = LoadError::Sizes {
        file: "P.cfg".to_owned(),
        message: "no size of N".to_owned(),
    };
    assert_eq!(sizes.to_string(), "the sizes of P.cfg: no size of N");
}
