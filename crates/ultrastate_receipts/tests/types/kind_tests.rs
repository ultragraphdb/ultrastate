// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::Kind;

#[test]
fn each_kind_is_written_and_read_by_its_name() {
    let names: Vec<&str> = Kind::ALL.iter().map(|kind| kind.as_str()).collect();
    let wanted = [
        "Configuration",
        "Module",
        "Core",
        "Proof",
        "Library",
        "Row",
        "Version",
        "Axioms",
        "Refused errors",
    ];
    assert_eq!(names, wanted);
    for kind in Kind::ALL {
        assert_eq!(Kind::parse(kind.as_str()), Some(kind));
        assert_eq!(kind.to_string(), kind.as_str());
    }
    assert_eq!(Kind::parse("Crate"), None);
    assert_eq!(Kind::parse("refused errors"), None);
}
