// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::Provenance;

use crate::utils_tests::synod_spec;

fn provenance(committed: bool) -> Provenance {
    Provenance::new(
        "2026-12-13 09:00:00 UTC",
        "examples/Spec.tla",
        "0123456789ab",
        committed,
        "N = 3, Buggy = FALSE",
        "gen spec spec/MC.cfg out",
    )
}

const HEADER: &str =
    "// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 09:00:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/Spec.tla (ultrastate 0123456789ab, committed)
// Model:      N = 3, Buggy = FALSE
// Command:    gen spec spec/MC.cfg out

";

#[test]
fn header_names_generator_parser_source_model_and_command() {
    assert_eq!(provenance(true).header(), HEADER);
}

#[test]
fn header_tells_an_uncommitted_source() {
    let header = provenance(false).header();
    assert!(
        header.contains("(ultrastate 0123456789ab, uncommitted changes)\n"),
        "{header}"
    );
}

#[test]
fn rust_header_starts_with_the_license() {
    let header = provenance(true).rust_header();
    assert!(header.starts_with("// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.\n"));
    assert!(header.contains("// SPDX-License-Identifier: Apache-2.0\n//\n// GENERATED CODE."));
    assert!(header.ends_with(HEADER));
}

#[test]
fn toml_header_comments_with_hashes() {
    let header = provenance(true).toml_header();
    assert!(header.starts_with("# GENERATED CODE. DO NOT EDIT"));
    assert!(header.contains("\n#\n# Generated:  2026-12-13 09:00:00 UTC\n"));
    assert!(!header.contains("//"));
}

#[test]
fn collect_names_the_source_from_the_repository_root() {
    let spec = std::fs::canonicalize(synod_spec()).unwrap();
    let header = Provenance::collect(&spec, "SynodPriest.tla", "N = 3", "gen").header();
    assert!(
        header.contains(
            "// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate "
        ),
        "{header}"
    );
    assert!(header.contains(" UTC\n"));
}
