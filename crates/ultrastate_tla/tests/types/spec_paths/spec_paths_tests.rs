// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_tla::{LoadError, SpecPaths, TlaModule};

use crate::utils_tests::synod_paths;

const WHOLE: &str = "# A comment.\n\nspec = s\nconfig = s/c\nlib = l\npaper = p\nout = ../o\n";

/// The empty folder `name`, without links.
fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("spec_paths")
        .join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

#[test]
fn each_path_starts_at_the_files_folder() {
    let dir = folder("whole");
    std::fs::write(dir.join(SpecPaths::FILE), WHOLE).unwrap();
    let paths = SpecPaths::read(&dir).unwrap();
    assert_eq!(paths.spec(), dir.join("s"));
    assert_eq!(paths.config(), dir.join("s/c"));
    assert_eq!(paths.lib(), dir.join("l"));
    assert_eq!(paths.paper(), dir.join("p"));
    assert_eq!(paths.out(), dir.join("../o"));
}

#[test]
fn the_nearest_file_above_is_found() {
    let dir = folder("nearest");
    let below = dir.join("a/b");
    std::fs::create_dir_all(&below).unwrap();
    assert_eq!(SpecPaths::find(&below), Ok(None));
    std::fs::write(dir.join(SpecPaths::FILE), WHOLE).unwrap();
    let paths = SpecPaths::read(&dir).unwrap();
    assert_eq!(SpecPaths::find(&below), Ok(Some(paths.clone())));
    assert_eq!(SpecPaths::find(&below.join("no.cfg")), Ok(Some(paths)));
}

#[test]
fn a_file_that_does_not_name_each_folder_once_is_refused() {
    let dir = folder("refused");
    let missing = SpecPaths::read(&dir).unwrap_err();
    assert!(matches!(&missing, LoadError::Paths(why) if why.contains(SpecPaths::FILE)));
    for (text, reason) in [
        (format!("{WHOLE}spec\n"), "`spec` is not `<name> = <path>`"),
        (
            format!("{WHOLE}spec =\n"),
            "`spec =` is not `<name> = <path>`",
        ),
        (
            format!("{WHOLE}docs = d\n"),
            "`docs` is none of spec, config, lib, paper, out",
        ),
        (format!("{WHOLE}spec = t\n"), "`spec` is given twice"),
        (WHOLE.replace("lib = l\n", ""), "`lib` is missing"),
    ] {
        std::fs::write(dir.join(SpecPaths::FILE), text).unwrap();
        let error = SpecPaths::find(&dir).unwrap_err();
        assert!(
            matches!(&error, LoadError::Paths(why) if why.ends_with(reason)),
            "{error}"
        );
    }
}

/// A model in a folder of its own resolves the specification and its library through the file.
#[test]
fn a_model_beside_no_module_resolves_the_specification() {
    let paths = synod_paths();
    let root = paths.config().join("MCSynodCluster.tla");
    let module = TlaModule::read(&root).unwrap();
    let names: Vec<&str> = module.sources().iter().map(|(name, _)| *name).collect();
    for name in ["SynodCluster", "SynodPriest", "Voting"] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    let library = TlaModule::library_of(&root).unwrap();
    assert_eq!(library.first().unwrap(), paths.config());
    assert_eq!(library.len(), 4);
}
