// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{Comparison, Status};

#[test]
fn each_status_as_the_report_writes_it() {
    let all = [
        Status::Current,
        Status::Edited,
        Status::Stale,
        Status::Missing,
        Status::Unchecked,
        Status::NoProof,
    ];
    let names: Vec<String> = all.iter().map(ToString::to_string).collect();
    assert_eq!(
        names,
        ["current", "edited", "stale", "missing", "unchecked", "none"]
    );
}

#[test]
fn a_comparison_holds_its_status_problems_and_stale_rows() {
    let plain = Comparison::new(Status::Stale, vec!["a".to_owned()]);
    assert_eq!(
        (plain.status(), plain.problems()),
        (Status::Stale, &["a".to_owned()][..])
    );
    assert!(plain.stale_rows().is_empty());
    let rows = plain.with_stale_rows(vec!["R".to_owned()]);
    assert_eq!(rows.stale_rows(), ["R"]);
}
