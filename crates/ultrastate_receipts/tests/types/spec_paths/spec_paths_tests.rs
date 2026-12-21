// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_receipts::SpecPaths;

use crate::utils_tests::Scratch;

const WHOLE: &str = "# A comment.\n\nspec = s\nconfig = s/c\nlib = l\npaper = p\nout = ../o\n";

#[test]
fn each_path_starts_at_the_files_folder() {
    let scratch = Scratch::new();
    let _file = scratch.put(SpecPaths::FILE, WHOLE);
    let paths = SpecPaths::read(scratch.root()).unwrap();
    let root = scratch.root();
    assert_eq!(paths.spec(), root.join("s"));
    assert_eq!(paths.config(), root.join("s/c"));
    assert_eq!(paths.lib(), root.join("l"));
    assert_eq!(paths.paper(), root.join("p"));
    assert_eq!(paths.out(), root.join("../o"));
    assert_eq!(
        paths.library(),
        [
            root.join("s/c"),
            root.join("s/c/lib"),
            root.join("s"),
            root.join("l")
        ]
    );
}

#[test]
fn a_dot_in_a_path_is_dropped() {
    let scratch = Scratch::new();
    let _file = scratch.put(SpecPaths::FILE, &WHOLE.replace("lib = l", "lib = ./l/."));
    assert_eq!(
        SpecPaths::read(scratch.root())
            .unwrap()
            .lib()
            .display()
            .to_string(),
        scratch.root().join("l").display().to_string()
    );
}

#[test]
fn the_nearest_file_above_is_found() {
    let scratch = Scratch::new();
    assert_eq!(SpecPaths::find(scratch.root()).unwrap(), None);
    let _file = scratch.put(SpecPaths::FILE, WHOLE);
    let found = SpecPaths::find(&scratch.root().join("a/b")).unwrap();
    assert_eq!(found, Some(SpecPaths::read(scratch.root()).unwrap()));
}

#[test]
fn only_a_newline_ends_a_line() {
    let scratch = Scratch::new();
    let _file = scratch.put(SpecPaths::FILE, &format!("# a\x0cb\u{2028}c\n{WHOLE}"));
    assert_eq!(
        SpecPaths::read(scratch.root()).unwrap().spec(),
        scratch.root().join("s")
    );
    let _crlf = scratch.put(SpecPaths::FILE, &WHOLE.replace('\n', "\r\n"));
    assert_eq!(
        SpecPaths::read(scratch.root()).unwrap().out(),
        scratch.root().join("../o")
    );
}

#[test]
fn a_line_that_names_no_folder_is_refused() {
    let scratch = Scratch::new();
    let cases = [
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
        (WHOLE.replace("spec = s\n", ""), "`spec` is missing"),
        (WHOLE.replace("config = s/c\n", ""), "`config` is missing"),
        (WHOLE.replace("paper = p\n", ""), "`paper` is missing"),
        (WHOLE.replace("out = ../o\n", ""), "`out` is missing"),
    ];
    for (text, reason) in cases {
        let file = scratch.put(SpecPaths::FILE, &text);
        let error = SpecPaths::read(scratch.root()).unwrap_err().to_string();
        assert_eq!(error, format!("{}: {reason}", file.display()));
    }
    std::fs::write(scratch.root().join(SpecPaths::FILE), [0xff_u8]).unwrap();
    assert!(SpecPaths::read(scratch.root())
        .unwrap_err()
        .to_string()
        .ends_with("not UTF-8"));
}

#[test]
fn the_folders_of_every_example_exist() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let checkout = ultrastate_receipts::Checkout::open(&root).unwrap();
    assert_eq!(checkout.examples().len(), 8);
    for example in checkout.examples() {
        let paths = SpecPaths::read(example).unwrap();
        for folder in [
            paths.spec(),
            paths.config(),
            paths.lib(),
            paths.paper(),
            paths.out(),
        ] {
            assert!(folder.is_dir(), "{}", folder.display());
        }
    }
}
