// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_codegen::GenCommand;

use crate::utils_tests::{synod_config, synod_copy, synod_model, synod_out};

/// `flags`, then the copy of the Synod specification folder the process's model is loaded from,
/// its configuration and `out`.
fn args(flags: &[&str], out: &Path) -> Vec<String> {
    let mut args: Vec<String> = flags.iter().map(|f| (*f).to_owned()).collect();
    args.extend([
        synod_copy().display().to_string(),
        synod_config().display().to_string(),
        out.display().to_string(),
    ]);
    args
}

#[test]
fn reports_a_crate_and_its_publishing() {
    let _model = synod_model();
    let out = synod_out("gen_report_crate");
    let flags = ["--folder_out_name=priest"];
    let report = GenCommand::parse(&args(&flags, &out))
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(report.path(), out.join("priest"));
    assert_eq!(report.int_type(), "i8");
    assert_eq!(report.set_type(), "u8");
    assert_eq!(report.publish().written().len(), 2);
    assert!(report.check().is_none());
    assert!(report.check_config().is_none());
    assert_eq!(
        report.to_string(),
        format!(
            "wrote {0} (Int = i8, Set = u8)\npublished {0}: 2 written, 0 unchanged, 0 removed",
            out.join("priest").display()
        )
    );
}

/// The check crate's oracle loads the configuration the run read: the path the report gives,
/// from the check crate's folder, leads to it.
#[test]
fn reports_the_check_crate_and_its_publishing() {
    let _model = synod_model();
    let out = synod_out("gen_report_check_crate");
    let flags = ["--check_crate", "--folder_out_name=priest"];
    let report = GenCommand::parse(&args(&flags, &out))
        .unwrap()
        .run()
        .unwrap();
    let check = report.check().unwrap();
    assert_eq!(check.written().len(), 71);
    assert!(
        report.to_string().ends_with(&format!(
            "\npublished {}: 71 written, 0 unchanged, 0 removed",
            out.join("priest_check").display()
        )),
        "{report}"
    );
    let config = report.check_config().unwrap();
    let expected: PathBuf = ["..", "..", "spec", "MCSynodCluster.cfg"].iter().collect();
    assert_eq!(config, expected);
    let resolved = out.join("priest_check").join(config);
    assert_eq!(
        resolved.canonicalize().unwrap(),
        synod_config().canonicalize().unwrap()
    );
}
