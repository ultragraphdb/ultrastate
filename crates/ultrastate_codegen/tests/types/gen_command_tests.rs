// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_codegen::{GenCommand, GenError};

use crate::utils_tests::{fixture, repo, scratch, synod_model};

fn parse(args: &[&str]) -> Result<GenCommand, GenError> {
    let owned: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    GenCommand::parse(&owned)
}

#[test]
fn reads_flags_in_any_position() {
    let command = parse(&[
        "spec",
        "--multiple_out_files",
        "a.cfg",
        "--folder_out_name=p_1",
        "out",
    ])
    .unwrap();
    assert!(command.is_multiple());
    assert_eq!(command.crate_name(), Some("p_1"));
    assert_eq!(command.spec_dir(), Path::new("spec"));
    assert_eq!(command.config(), Path::new("a.cfg"));
    assert_eq!(command.out(), Path::new("out"));
}

#[test]
fn defaults_to_one_module_without_a_name() {
    let command = parse(&["spec", "a.cfg", "out.rs"]).unwrap();
    assert!(!command.is_multiple());
    assert_eq!(command.crate_name(), None);
}

#[test]
fn refuses_an_unknown_flag() {
    let error = parse(&["--fast", "spec", "a.cfg", "out"]).unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("unknown flag --fast\nusage: gen"),
        "{error}"
    );
}

#[test]
fn refuses_a_crate_name_rust_does_not_take() {
    for name in ["Paxos", "1paxos", "pax-os", ""] {
        let flag = format!("--folder_out_name={name}");
        let error = parse(&[&flag, "spec", "a.cfg", "out"]).unwrap_err();
        assert!(matches!(error, GenError::Usage(_)), "{name}: {error}");
    }
}

#[test]
fn refuses_other_than_three_paths() {
    let error = parse(&["spec", "a.cfg"]).unwrap_err();
    assert!(
        error.to_string().starts_with("2 paths given, 3 expected"),
        "{error}"
    );
    assert!(parse(&["a", "b", "c", "d"]).is_err());
}

#[test]
fn replays_from_the_repository_root() {
    let top = std::fs::canonicalize(repo()).unwrap();
    let spec = repo().join("examples/paxos/paxos_simple/spec");
    let args = [
        "--multiple_out_files".to_owned(),
        spec.display().to_string(),
        spec.join("MCSynodCluster.cfg").display().to_string(),
        "/nowhere/out".to_owned(),
    ];
    let command = GenCommand::parse(&args).unwrap();
    assert_eq!(
        command.command_line(&top),
        "gen --multiple_out_files examples/paxos/paxos_simple/spec \
         examples/paxos/paxos_simple/spec/MCSynodCluster.cfg /nowhere/out"
    );
}

#[test]
fn refuses_a_foreign_file_before_loading() {
    let dir = scratch("gen_command_foreign");
    std::fs::create_dir_all(dir.join("p/src")).unwrap();
    std::fs::write(dir.join("p/src/hand.rs"), "fn hand() {}\n").unwrap();
    let args = [
        "--folder_out_name=p".to_owned(),
        fixture("").display().to_string(),
        fixture("Constructs.cfg").display().to_string(),
        dir.display().to_string(),
    ];
    let error = GenCommand::parse(&args).unwrap().run().unwrap_err();
    assert!(matches!(error, GenError::NotGenerated(_)), "{error}");
}

#[test]
fn a_second_model_is_refused_in_one_process() {
    let _synod = synod_model();
    let args = [
        fixture("").display().to_string(),
        fixture("Constructs.cfg").display().to_string(),
        scratch("gen_command_second")
            .join("out.rs")
            .display()
            .to_string(),
    ];
    let error = GenCommand::parse(&args).unwrap().run().unwrap_err();
    assert!(matches!(error, GenError::Load(_)), "{error}");
}

#[test]
fn refuses_a_missing_spec_folder() {
    let args = [
        "/no/such/spec".to_owned(),
        "a.cfg".to_owned(),
        "out.rs".to_owned(),
    ];
    let error = GenCommand::parse(&args).unwrap().run().unwrap_err();
    assert!(matches!(error, GenError::Io { .. }), "{error}");
}
