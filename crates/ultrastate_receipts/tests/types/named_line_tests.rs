// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{Kind, NamedLine};

#[test]
fn a_line_names_its_kind_name_and_value() {
    let line = NamedLine::new(
        Kind::RefusedErrors,
        "conformance/refused/checks.txt",
        "ab12",
    );
    assert_eq!(
        line.to_string(),
        "- Refused errors `conformance/refused/checks.txt`: `ab12`"
    );
    assert_eq!(
        (line.kind(), line.name(), line.value()),
        (
            Kind::RefusedErrors,
            "conformance/refused/checks.txt",
            "ab12"
        )
    );
}
