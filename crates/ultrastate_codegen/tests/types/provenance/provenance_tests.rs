// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_codegen::Provenance;

use crate::utils_tests::{scratch, synod_spec};

fn provenance() -> Provenance {
    Provenance::new(
        "2026-12-13 09:00:00 UTC",
        "examples/Spec.tla",
        "0123456789ab",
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
// Source:     examples/Spec.tla
// Inputs:     sha256 0123456789ab
// Commit:     unknown (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: not checked, budget 200000000
// Command:    gen spec spec/MC.cfg out

";

#[test]
fn header_names_generator_parser_source_model_and_command() {
    assert_eq!(provenance().header(), HEADER);
}

#[test]
fn header_tells_obligations_checked() {
    let header = provenance().with_obligations(true).header();
    assert_eq!(
        header,
        HEADER.replace("Obligations: not checked", "Obligations: checked")
    );
}

#[test]
fn header_tells_the_obligations_budget() {
    let header = provenance().with_budget(688_747_536).header();
    assert_eq!(
        header,
        HEADER.replace("budget 200000000", "budget 688747536")
    );
}

#[test]
fn header_names_the_sizes_after_the_model() {
    let sized = provenance().with_sizes(Some("N = 65536")).header();
    let model = HEADER.lines().find(|l| l.starts_with("// Model:")).unwrap();
    let both = format!("{model}\n// Sizes:      N = 65536");
    assert_eq!(sized, HEADER.replace(model, &both));
    assert_eq!(provenance().with_sizes(None).header(), HEADER);
}

#[test]
fn header_names_the_commit_for_information() {
    let header = provenance().with_commit("named").header();
    assert_eq!(
        header,
        HEADER.replace("Commit:     unknown", "Commit:     named")
    );
}

#[test]
fn rust_header_starts_with_the_license() {
    let header = provenance().rust_header();
    assert!(header.starts_with("// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.\n"));
    assert!(header.contains("// SPDX-License-Identifier: Apache-2.0\n//\n// GENERATED CODE."));
    assert!(header.ends_with(HEADER));
}

#[test]
fn toml_header_comments_with_hashes() {
    let header = provenance().toml_header();
    assert!(header.starts_with("# GENERATED CODE. DO NOT EDIT"));
    assert!(header.contains("\n#\n# Generated:  2026-12-13 09:00:00 UTC\n"));
    assert!(!header.contains("//"));
}

#[test]
fn collect_names_the_source_from_the_repository_root() {
    let spec = std::fs::canonicalize(synod_spec()).unwrap();
    let source = spec.join("SynodPriest.tla");
    let header = Provenance::collect(
        &spec,
        &source,
        std::slice::from_ref(&source),
        "N = 3",
        "gen",
    )
    .unwrap()
    .header();
    assert!(
        header.contains(
            "// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla\n// Inputs:     sha256 "
        ),
        "{header}"
    );
    assert!(header.contains(" UTC\n"));
}

/// The line `Inputs:` of the header collected for the files `names` of `dir`.
fn inputs_line(dir: &Path, names: &[&str]) -> String {
    let inputs: Vec<PathBuf> = names.iter().map(|name| dir.join(name)).collect();
    let header = Provenance::collect(dir, &inputs[0], &inputs, "", "gen")
        .unwrap()
        .header();
    let line = header.lines().find(|l| l.starts_with("// Inputs:"));
    line.unwrap().to_owned()
}

/// The expected hash is `shasum -a 256 MC.cfg Node.tla | shasum -a 256`, run in a folder whose
/// files hold `a` and `b`, each with a line break.
#[test]
fn the_inputs_are_named_by_their_content_alone() {
    let (here, there) = (scratch("provenance_here"), scratch("provenance_there"));
    for dir in [&here, &there] {
        std::fs::write(dir.join("MC.cfg"), "a\n").unwrap();
        std::fs::write(dir.join("Node.tla"), "b\n").unwrap();
    }
    let line = inputs_line(&here, &["MC.cfg", "Node.tla"]);
    assert_eq!(
        line,
        "// Inputs:     sha256 5a10c777d334eaff40cdf66f74a4daef07fabfc8df47a1dc4d9935884f40c180"
    );
    assert_eq!(inputs_line(&there, &["Node.tla", "MC.cfg"]), line);
    for (file, text) in [("MC.cfg", "a\n"), ("Node.tla", "b\n")] {
        std::fs::write(there.join(file), "c\n").unwrap();
        assert_ne!(inputs_line(&there, &["MC.cfg", "Node.tla"]), line, "{file}");
        std::fs::write(there.join(file), text).unwrap();
    }
}

#[test]
fn an_input_that_cannot_be_read_is_an_error() {
    let dir = scratch("provenance_missing");
    let missing = dir.join("Missing.tla");
    let error = Provenance::collect(&dir, &missing, std::slice::from_ref(&missing), "", "gen");
    assert!(error.unwrap_err().to_string().contains("Missing.tla"));
}
