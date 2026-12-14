// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{LoadError, TlaModule};

use crate::utils_tests::{fixture, synod_spec};

#[test]
fn a_module_resolves_its_imports_from_its_folder_and_lib() {
    let module = TlaModule::read(&synod_spec().join("SynodCluster.tla")).unwrap();
    assert!(module.root().ends_with("SynodCluster.tla"));
    let step = module.definition("Step").unwrap();
    assert_eq!(module.definition_name(step), "Step");
    assert!(!module.is_standard(step));
    let location = module.definition_location(step);
    assert_eq!(location.module(), "SynodPriest");
    assert!(module.definition("nets").is_none());
    assert!(
        module.definition("net").is_none(),
        "a variable is not a definition"
    );
}

#[test]
fn a_standard_definition_is_marked() {
    let module = TlaModule::read(&fixture("Accepted.tla")).unwrap();
    let range = module
        .spec()
        .defs
        .iter()
        .position(|def| def.name.as_str() == "..")
        .unwrap();
    let range = tla_tools_resolve::DefId(u32::try_from(range).unwrap());
    assert!(module.is_standard(range));
}

#[test]
fn a_location_counts_lines_and_columns_from_one() {
    let module = TlaModule::read(&fixture("Accepted.tla")).unwrap();
    let node = module.definition("Node").unwrap();
    let location = module.definition_location(node);
    assert_eq!(
        (location.module(), location.line(), location.column()),
        ("Accepted", 4, 1)
    );
    assert_eq!(location.to_string(), "Accepted.tla:4:1");
}

#[test]
fn a_missing_module_is_a_load_error() {
    let error = TlaModule::read(&fixture("Missing.tla")).unwrap_err();
    assert!(matches!(&error, LoadError::Load(message) if message.contains("Missing.tla")));
}

#[test]
fn a_module_reads_with_explicit_library_folders() {
    let module = TlaModule::read_with(&synod_spec().join("SynodPriest.tla"), &[]).unwrap();
    assert!(module.definition("Node").is_some());
}

#[test]
fn the_sources_are_the_modules_read_besides_the_standard_ones_with_their_text() {
    let module = TlaModule::read(&synod_spec().join("SynodCluster.tla")).unwrap();
    let sources = module.sources();
    let names: Vec<&str> = sources.iter().map(|(name, _)| *name).collect();
    for name in ["SynodCluster", "SynodPriest", "Voting"] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    for standard in ["Integers", "Naturals", "FiniteSets", "Sequences"] {
        assert!(!names.contains(&standard), "{standard} in {names:?}");
    }
    let priest = std::fs::read_to_string(synod_spec().join("SynodPriest.tla")).unwrap();
    assert!(sources.contains(&("SynodPriest", priest.as_str())));
}
