// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_codegen::{GenCommand, GenError, IntStorage};

use crate::utils_tests::{fixture, repo, scratch, synod_config, synod_model};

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
    assert_eq!(command.crate_name(), "p_1");
    assert_eq!(command.spec_dir(), Path::new("spec"));
    assert_eq!(command.config(), Path::new("a.cfg"));
    assert_eq!(command.out(), Path::new("out"));
}

#[test]
fn defaults_to_one_module_and_checked_obligations() {
    let command = parse(&["--folder_out_name=p", "spec", "a.cfg", "out"]).unwrap();
    assert!(!command.is_multiple());
    assert!(!command.skips_obligations());
    assert!(!command.writes_check_crate());
    assert_eq!(command.obligation_budget(), 200_000_000);
}

#[test]
fn reads_the_obligations_budget() {
    let flags = ["--obligation_budget=688747536", "--folder_out_name=p"];
    let command = parse(&[&flags[..], &["spec", "a.cfg", "out"]].concat()).unwrap();
    assert_eq!(command.obligation_budget(), 688_747_536);
    assert_eq!(
        command.command_line(Path::new("/")),
        "gen --obligation_budget=688747536 --folder_out_name=p spec a.cfg out"
    );
}

#[test]
fn refuses_a_budget_other_than_a_positive_integer() {
    for budget in ["0", "-1", "2e8", "", "18446744073709551616"] {
        let flag = format!("--obligation_budget={budget}");
        let error = parse(&[&flag, "--folder_out_name=p", "spec", "a.cfg", "out"]).unwrap_err();
        assert_eq!(
            error,
            GenError::Usage(format!("{flag}: a budget of evaluations above 0")),
            "{budget}"
        );
    }
}

#[test]
fn reads_the_flag_that_writes_the_check_crate() {
    let command = parse(&[
        "--check_crate",
        "spec",
        "a.cfg",
        "--folder_out_name=p",
        "out",
    ]);
    let command = command.unwrap();
    assert!(command.writes_check_crate());
    assert_eq!(
        command.command_line(Path::new("/")),
        "gen --check_crate --folder_out_name=p spec a.cfg out"
    );
}

#[test]
fn reads_the_flag_that_skips_the_obligations() {
    let command = parse(&[
        "spec",
        "--skip_obligations",
        "--folder_out_name=p",
        "a.cfg",
        "out",
    ]);
    let command = command.unwrap();
    assert!(command.skips_obligations());
    assert_eq!(
        command.command_line(Path::new("/")),
        "gen --skip_obligations --folder_out_name=p spec a.cfg out"
    );
}

#[test]
fn refuses_a_missing_crate_name() {
    let error = parse(&["spec", "a.cfg", "out"]).unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("--folder_out_name=<name>: the folder and name of the crate\nusage: gen"),
        "{error}"
    );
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
    let spec = repo().join("crates/ultrastate_codegen/tests/fixtures/clusters");
    let args = [
        "--multiple_out_files".to_owned(),
        "--folder_out_name=p".to_owned(),
        spec.display().to_string(),
        spec.join("TinyCluster.cfg").display().to_string(),
        "/nowhere/out".to_owned(),
    ];
    let command = GenCommand::parse(&args).unwrap();
    assert_eq!(
        command.command_line(&top),
        "gen --multiple_out_files --folder_out_name=p \
         crates/ultrastate_codegen/tests/fixtures/clusters \
         crates/ultrastate_codegen/tests/fixtures/clusters/TinyCluster.cfg /nowhere/out"
    );
}

/// The replay reads the sizes' file from the root too.
#[test]
fn replays_the_sizes_from_the_repository_root() {
    let top = std::fs::canonicalize(repo()).unwrap();
    let machines = repo().join("crates/ultrastate_codegen/tests/fixtures/machines");
    let sizes = machines.join("TableProduction.cfg").display().to_string();
    let flag = format!("--sizes={sizes}");
    let command = parse(&[&flag, "--unsigned", "--folder_out_name=p", "s", "c", "o"]).unwrap();
    assert_eq!(command.sizes(), Some(Path::new(&sizes)));
    assert_eq!(command.storage(), IntStorage::Unsigned);
    let line = command.command_line(&top);
    let shown = "gen --sizes=crates/ultrastate_codegen/tests/fixtures/machines/TableProduction.cfg \
                 --unsigned --folder_out_name=p ";
    assert!(line.starts_with(shown), "{line}");

    let plain = parse(&["--folder_out_name=p", "s", "c", "o"]).unwrap();
    assert_eq!((plain.sizes(), plain.storage()), (None, IntStorage::Signed));
    assert!(!plain.steps_in_place());
    let in_place = parse(&["--in_place", "--folder_out_name=p", "s", "c", "o"]).unwrap();
    assert!(in_place.steps_in_place());
    let alone = "--manifest=standalone";
    let standalone = parse(&[alone, "--folder_out_name=p", "s", "c", "o"]).unwrap();
    assert!(standalone.stands_alone() && !plain.stands_alone());
    let other = parse(&["--manifest=own", "--folder_out_name=p", "s", "c", "o"]);
    let said = other.unwrap_err().to_string();
    assert!(
        said.starts_with("--manifest=own: the manifests inherit"),
        "{said}"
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
        "--folder_out_name=p".to_owned(),
        fixture("").display().to_string(),
        fixture("Constructs.cfg").display().to_string(),
        scratch("gen_command_second").display().to_string(),
    ];
    let error = GenCommand::parse(&args).unwrap().run().unwrap_err();
    assert!(matches!(error, GenError::Load(_)), "{error}");
}

#[test]
fn refuses_a_missing_spec_folder() {
    let args = [
        "--folder_out_name=p".to_owned(),
        "/no/such/spec".to_owned(),
        "a.cfg".to_owned(),
        scratch("gen_command_no_spec").display().to_string(),
    ];
    let error = GenCommand::parse(&args).unwrap().run().unwrap_err();
    assert!(matches!(error, GenError::Io { .. }), "{error}");
}

#[test]
fn refuses_an_out_path_that_is_not_a_folder() {
    let out = scratch("gen_command_out_file").join("out.rs");
    let args = [
        "--folder_out_name=p".to_owned(),
        fixture("").display().to_string(),
        fixture("Constructs.cfg").display().to_string(),
        out.display().to_string(),
    ];
    let error = GenCommand::parse(&args).unwrap().run().unwrap_err();
    assert!(
        error.to_string().starts_with(&format!(
            "{} is not a folder: gen writes the crate <out>/<name> into an existing folder\nusage:",
            out.display()
        )),
        "{error}"
    );
    assert!(!out.exists());
}

#[test]
fn refuses_a_spec_folder_that_does_not_hold_the_step_module() {
    let _synod = synod_model();
    let elsewhere = repo().join("crates");
    let args = [
        "--folder_out_name=p".to_owned(),
        elsewhere.display().to_string(),
        synod_config().display().to_string(),
        scratch("gen_command_elsewhere").display().to_string(),
    ];
    let error = GenCommand::parse(&args).unwrap().run().unwrap_err();
    assert!(matches!(error, GenError::Usage(_)), "{error}");
    assert!(
        error
            .to_string()
            .contains("SynodPriest.tla, the module that defines Step"),
        "{error}"
    );
}
