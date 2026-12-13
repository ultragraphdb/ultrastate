// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::{CrateWriter, GeneratedFile, Provenance};

use crate::utils_tests::scratch;

#[test]
fn counts_what_publishing_changed() {
    let dir = scratch("publish_report");
    let provenance = Provenance::new("t", "Spec.tla", "c", true, "N = 1", "gen");
    let files = [GeneratedFile::new(
        "src/lib.rs",
        "pub fn f() {}\n".to_owned(),
    )];
    let report = CrateWriter::new(&dir).write(&files, &provenance).unwrap();
    assert_eq!(report.written().len(), 1);
    assert!(report.kept().is_empty());
    assert!(report.removed().is_empty());
    assert_eq!(
        report.to_string(),
        format!(
            "published {}: 1 written, 0 unchanged, 0 removed",
            dir.display()
        )
    );
}
