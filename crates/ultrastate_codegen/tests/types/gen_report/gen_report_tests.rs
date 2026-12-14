// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::GenCommand;

use crate::utils_tests::{scratch, synod_config, synod_model, synod_spec};

fn args(flags: &[&str], out: &std::path::Path) -> Vec<String> {
    let mut args: Vec<String> = flags.iter().map(|f| (*f).to_owned()).collect();
    args.extend([
        synod_spec().display().to_string(),
        synod_config().display().to_string(),
        out.display().to_string(),
    ]);
    args
}

#[test]
fn reports_a_crate_and_its_publishing() {
    let _model = synod_model();
    let dir = scratch("gen_report_crate");
    let flags = ["--folder_out_name=priest"];
    let report = GenCommand::parse(&args(&flags, &dir))
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(report.path(), dir.join("priest"));
    assert_eq!(report.int_type(), "i8");
    assert_eq!(report.set_type(), "u8");
    assert_eq!(report.publish().written().len(), 2);
    assert!(report.check().is_none());
    assert_eq!(
        report.to_string(),
        format!(
            "wrote {0} (Int = i8, Set = u8)\npublished {0}: 2 written, 0 unchanged, 0 removed",
            dir.join("priest").display()
        )
    );
}

#[test]
fn reports_the_check_crate_and_its_publishing() {
    let _model = synod_model();
    let dir = scratch("gen_report_check_crate");
    let flags = ["--check_crate", "--folder_out_name=priest"];
    let report = GenCommand::parse(&args(&flags, &dir))
        .unwrap()
        .run()
        .unwrap();
    let check = report.check().unwrap();
    assert_eq!(check.written().len(), 34);
    assert!(
        report.to_string().ends_with(&format!(
            "\npublished {}: 34 written, 0 unchanged, 0 removed",
            dir.join("priest_check").display()
        )),
        "{report}"
    );
    let model = dir.join("priest_check/src/types/synod_cluster_model/mod.rs");
    let model = std::fs::read_to_string(model).unwrap();
    let line = model.lines().find(|l| l.contains("CONFIG: &")).unwrap();
    let path = dir
        .join("priest_check")
        .join(line.split('"').nth(1).unwrap());
    assert_eq!(
        path.canonicalize().unwrap(),
        synod_config().canonicalize().unwrap()
    );
}
