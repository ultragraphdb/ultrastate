// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{code_of, core_sha256, is_comment, sha256, sha256_of};

use crate::utils_tests::Scratch;

const HEADER: &str = "// GENERATED CODE. DO NOT EDIT\n//\n// Generator: g\n\n";

fn crate_with(scratch: &Scratch, header: &str) -> std::path::PathBuf {
    let _manifest = scratch.put(
        "c/Cargo.toml",
        &format!("{}[package]\n", header.replace("//", "#")),
    );
    let _lib = scratch.put("c/src/lib.rs", &format!("{header}//! Doc.\npub mod a;\n"));
    let _a = scratch.put("c/src/a/mod.rs", &format!("{header}pub struct A;\n"));
    let _t = scratch.put("c/tests/t.rs", &format!("{header}fn t() {{}}\n"));
    scratch.root().join("c")
}

#[test]
fn the_sha256_of_bytes_and_of_a_file() {
    assert_eq!(
        sha256(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let scratch = Scratch::new();
    let file = scratch.put("f", "abc");
    assert_eq!(sha256_of(&file).unwrap(), Some(sha256("abc")));
    assert_eq!(sha256_of(&scratch.root().join("none")).unwrap(), None);
    assert_eq!(sha256_of(scratch.root()).unwrap(), None);
}

#[test]
fn a_comment_line_of_a_header() {
    for line in ["//", "#", "// a", "# a"] {
        assert!(is_comment(line), "{line}");
    }
    for line in ["//!", "///", "#!", "#[x]", "//a", "#a", " // a", ""] {
        assert!(!is_comment(line), "{line}");
    }
}

#[test]
fn the_code_starts_below_the_leading_comments_and_blank_lines() {
    let cases = [
        (format!("{HEADER}a\n\n// b\n"), "a\n\n// b\n"),
        ("a\n".to_owned(), "a\n"),
        ("a".to_owned(), "a\n"),
        ("//! Doc.\n".to_owned(), "//! Doc.\n"),
        ("#![no_std]\n".to_owned(), "#![no_std]\n"),
        ("# a\n#\n\n\n[b]\n".to_owned(), "[b]\n"),
        (String::new(), "\n"),
        ("// only\n\n".to_owned(), "\n"),
        ("\n\na\n".to_owned(), "a\n"),
        ("a\n\n".to_owned(), "a\n\n"),
    ];
    for (text, code) in cases {
        assert_eq!(code_of(&text), code, "{text:?}");
    }
}

#[test]
fn the_hash_is_over_one_line_for_each_file_in_the_order_of_the_paths() {
    let scratch = Scratch::new();
    let lines = [
        (sha256("[package]\n"), "Cargo.toml"),
        (sha256("pub struct A;\n"), "src/a/mod.rs"),
        (sha256("//! Doc.\npub mod a;\n"), "src/lib.rs"),
        (sha256("fn t() {}\n"), "tests/t.rs"),
    ];
    let joined: String = lines
        .iter()
        .map(|(value, path)| format!("{value}  {path}\n"))
        .collect();
    assert_eq!(
        core_sha256(&crate_with(&scratch, HEADER)).unwrap(),
        Some(sha256(joined))
    );
}

#[test]
fn a_header_does_not_count_and_the_code_the_path_and_each_file_do() {
    let scratch = Scratch::new();
    let core = crate_with(&scratch, HEADER);
    let before = core_sha256(&core).unwrap().unwrap();
    let _again = crate_with(
        &scratch,
        &HEADER.replace('g', "another generator\n// of two lines"),
    );
    assert_eq!(core_sha256(&core).unwrap().unwrap(), before);
    let _readme = scratch.put("c/README.md", "not of the crate's code");
    assert_eq!(core_sha256(&core).unwrap().unwrap(), before);
    let _crlf = scratch.put(
        "c/src/a/mod.rs",
        &format!("{HEADER}pub struct A;\n").replace('\n', "\r\n"),
    );
    assert_eq!(core_sha256(&core).unwrap().unwrap(), before);
    let mut seen = vec![before];
    let _b = scratch.put("c/src/a/mod.rs", &format!("{HEADER}pub struct B;\n"));
    seen.push(core_sha256(&core).unwrap().unwrap());
    std::fs::rename(core.join("tests/t.rs"), core.join("tests/u.rs")).unwrap();
    seen.push(core_sha256(&core).unwrap().unwrap());
    let _new = scratch.put("c/src/b.rs", "");
    seen.push(core_sha256(&core).unwrap().unwrap());
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 4);
}

#[test]
fn a_folder_without_a_manifest_is_no_crate_and_a_crate_needs_utf8() {
    let scratch = Scratch::new();
    assert_eq!(core_sha256(scratch.root()).unwrap(), None);
    let _manifest = scratch.put("Cargo.toml", "[package]\n");
    assert_eq!(
        core_sha256(scratch.root()).unwrap(),
        Some(sha256(format!("{}  Cargo.toml\n", sha256("[package]\n"))))
    );
    std::fs::create_dir_all(scratch.root().join("src")).unwrap();
    std::fs::write(scratch.root().join("src/lib.rs"), [0xff_u8]).unwrap();
    assert!(core_sha256(scratch.root())
        .unwrap_err()
        .to_string()
        .ends_with("not UTF-8"));
}

#[test]
fn a_link_to_a_folder_is_not_followed() {
    let scratch = Scratch::new();
    let core = crate_with(&scratch, HEADER);
    let before = core_sha256(&core).unwrap();
    let _outside = scratch.put("outside/x.rs", "pub fn x() {}\n");
    std::os::unix::fs::symlink(scratch.root().join("outside"), core.join("src/linked")).unwrap();
    assert_eq!(core_sha256(&core).unwrap(), before);
}

#[test]
fn a_broken_link_is_no_file_of_the_core() {
    let scratch = Scratch::new();
    let core = crate_with(&scratch, HEADER);
    let before = core_sha256(&core).unwrap();
    std::os::unix::fs::symlink(scratch.root().join("gone.rs"), core.join("src/broken.rs")).unwrap();
    assert_eq!(core_sha256(&core).unwrap(), before);
}
