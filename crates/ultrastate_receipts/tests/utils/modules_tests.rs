// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{library, module_file, modules, STANDARD};

use crate::utils_tests::Scratch;

#[test]
fn each_module_comes_from_the_first_folder_that_holds_it() {
    let scratch = Scratch::new();
    let root = scratch.put(
        "m/Root.tla",
        "---- MODULE Root ----\nEXTENDS Integers, Lib\nI == INSTANCE Inner\n====\n",
    );
    let _lib = scratch.put("l/Lib.tla", "---- MODULE Lib ----\nEXTENDS Deep\n====\n");
    let _b = scratch.put("l/b/Deep.tla", "---- MODULE Deep ----\n====\n");
    let _a = scratch.put("l/a/Deep.tla", "---- MODULE Deep ----\n====\n");
    let _inner = scratch.put("m/Inner.tla", "---- MODULE Inner ----\n====\n");
    let _shadowed = scratch.put("l/Inner.tla", "---- MODULE Inner ----\n====\n");
    let folders = [
        scratch.root().join("m"),
        scratch.root().join("none"),
        scratch.root().join("l"),
    ];
    let found: Vec<(String, String)> = modules(&root, &folders)
        .unwrap()
        .into_iter()
        .map(|(name, file)| {
            (
                name,
                file.strip_prefix(scratch.root())
                    .unwrap()
                    .display()
                    .to_string(),
            )
        })
        .collect();
    let wanted = [
        ("Root", "m/Root.tla"),
        ("Inner", "m/Inner.tla"),
        ("Lib", "l/Lib.tla"),
        ("Deep", "l/a/Deep.tla"),
    ];
    let wanted: Vec<(String, String)> = wanted
        .iter()
        .map(|(n, f)| ((*n).to_owned(), (*f).to_owned()))
        .collect();
    assert_eq!(found, wanted);
    let refused = modules(&root, &folders[..1]).unwrap_err().to_string();
    assert_eq!(
        refused,
        format!("no module Lib in {}", folders[0].display())
    );
}

#[test]
fn a_module_reached_twice_is_read_once_and_standard_modules_never() {
    let scratch = Scratch::new();
    let root = scratch.put(
        "R.tla",
        "---- MODULE R ----\nEXTENDS A, B, Naturals, TLC\n====\n",
    );
    let _a = scratch.put("A.tla", "---- MODULE A ----\nEXTENDS C, R\n====\n");
    let _b = scratch.put("B.tla", "---- MODULE B ----\nEXTENDS C\n====\n");
    let _c = scratch.put("C.tla", "---- MODULE C ----\n====\n");
    let names: Vec<String> = modules(&root, &[scratch.root().to_path_buf()])
        .unwrap()
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(names, ["R", "A", "B", "C"]);
    assert!(STANDARD.contains(&"Naturals") && STANDARD.contains(&"_Possible"));
}

#[test]
fn the_library_of_a_folder_in_the_order_of_names() {
    let scratch = Scratch::new();
    for path in ["f/b.tla", "f/a/z.tla", "f/c.cfg", "f/.tla", "f/Z.tla"] {
        let _file = scratch.put(path, "");
    }
    let found: Vec<String> = library(&scratch.root().join("f"))
        .unwrap()
        .iter()
        .map(|f| {
            f.strip_prefix(scratch.root())
                .unwrap()
                .display()
                .to_string()
        })
        .collect();
    assert_eq!(found, ["f/Z.tla", "f/a/z.tla", "f/b.tla"]);
    assert!(library(&scratch.root().join("none")).unwrap().is_empty());
    assert_eq!(library(&scratch.root().join("f/b.tla")).unwrap().len(), 1);
    assert!(library(&scratch.root().join("f/c.cfg")).unwrap().is_empty());
    let folders = [scratch.root().join("f")];
    assert_eq!(
        module_file("z", &folders).unwrap(),
        Some(scratch.root().join("f/a/z.tla"))
    );
    assert_eq!(module_file("y", &folders).unwrap(), None);
}
