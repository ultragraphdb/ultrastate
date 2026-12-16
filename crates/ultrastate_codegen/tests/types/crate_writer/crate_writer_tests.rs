// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_codegen::{CrateWriter, GenError, GeneratedFile, Provenance};

use crate::utils_tests::{bodies, scratch};

fn provenance(time: &str) -> Provenance {
    Provenance::new(time, "Spec.tla", "c", "N = 1", "gen")
}

fn files(lib: &str) -> Vec<GeneratedFile> {
    vec![
        GeneratedFile::new("Cargo.toml", "[package]\nname = \"p\"\n".to_owned()),
        GeneratedFile::new("src/lib.rs", format!("mod a;\npub use a::f;\n{lib}")),
        GeneratedFile::new("src/a.rs", "/// f.\npub fn f() {}\n".to_owned()),
    ]
}

fn read(dir: &Path, file: &str) -> String {
    std::fs::read_to_string(dir.join(file)).unwrap()
}

#[test]
fn writes_formatted_files_with_header_and_hash() {
    let dir = scratch("writer_first");
    let report = CrateWriter::new(&dir)
        .write(&files(""), &provenance("t1"))
        .unwrap();
    assert_eq!(report.written().len(), 3);
    let lib = read(&dir, "src/lib.rs");
    assert!(lib.contains("// Generated:  t1\n"));
    assert!(lib.contains("// Content:    sha256 "));
    assert!(lib.ends_with("\n\nmod a;\npub use a::f;\n"), "{lib}");
    let manifest = read(&dir, "Cargo.toml");
    assert!(manifest.contains("# Content:    sha256 "), "{manifest}");
    assert!(!dir.join(".staging").exists());
}

#[test]
fn keeps_unchanged_files_with_their_header() {
    let dir = scratch("writer_unchanged");
    let writer = CrateWriter::new(&dir);
    let _first = writer.write(&files(""), &provenance("t1")).unwrap();
    let report = writer.write(&files(""), &provenance("t2")).unwrap();
    assert_eq!(report.kept().len(), 3);
    assert!(report.written().is_empty());
    assert!(read(&dir, "src/lib.rs").contains("// Generated:  t1\n"));
}

#[test]
fn keeps_files_whose_header_differs_in_the_commit_alone() {
    let dir = scratch("writer_commit");
    let writer = CrateWriter::new(&dir);
    let _first = writer.write(&files(""), &provenance("t1")).unwrap();
    let other = provenance("t1").with_commit("other");
    let report = writer.write(&files(""), &other).unwrap();
    assert_eq!(report.kept().len(), 3);
    assert!(report.written().is_empty());
}

#[test]
fn rewrites_every_file_whose_provenance_changed() {
    let dir = scratch("writer_provenance");
    let writer = CrateWriter::new(&dir);
    let _first = writer.write(&files(""), &provenance("t1")).unwrap();
    let moved = Provenance::new("t2", "Spec.tla", "d", "N = 1", "gen");
    let report = writer.write(&files(""), &moved).unwrap();
    assert_eq!(report.written().len(), 3);
    assert!(report.kept().is_empty());
    let lib = read(&dir, "src/lib.rs");
    assert!(
        lib.contains("// Source:     Spec.tla\n// Inputs:     sha256 d\n"),
        "{lib}"
    );
    assert!(lib.contains("// Generated:  t2\n"), "{lib}");
}

#[test]
fn rewrites_a_changed_file_only() {
    let dir = scratch("writer_changed");
    let writer = CrateWriter::new(&dir);
    let _first = writer.write(&files(""), &provenance("t1")).unwrap();
    let report = writer
        .write(&files("/// g.\npub fn g() {}\n"), &provenance("t2"))
        .unwrap();
    assert_eq!(report.written(), [Path::new("src/lib.rs")]);
    assert_eq!(report.kept().len(), 2);
    assert!(read(&dir, "src/lib.rs").contains("// Generated:  t2\n"));
    assert!(read(&dir, "src/a.rs").contains("// Generated:  t1\n"));
}

#[test]
fn replaces_a_hand_edit() {
    let dir = scratch("writer_hand_edit");
    let writer = CrateWriter::new(&dir);
    let _first = writer.write(&files(""), &provenance("t1")).unwrap();
    let edited = read(&dir, "src/a.rs").replace("pub fn f() {}", "pub fn f() { /* mine */ }");
    std::fs::write(dir.join("src/a.rs"), edited).unwrap();
    let report = writer.write(&files(""), &provenance("t2")).unwrap();
    assert_eq!(report.written(), [Path::new("src/a.rs")]);
    assert!(!read(&dir, "src/a.rs").contains("mine"));
}

#[test]
fn removes_stale_generated_files_and_their_folders() {
    let dir = scratch("writer_stale");
    let writer = CrateWriter::new(&dir);
    let mut old = files("");
    old.push(GeneratedFile::new(
        "src/old/gone.rs",
        "fn gone() {}\n".to_owned(),
    ));
    let _first = writer.write(&old, &provenance("t1")).unwrap();
    assert!(dir.join("src/old/gone.rs").exists());
    let report = writer.write(&files(""), &provenance("t2")).unwrap();
    assert_eq!(report.removed(), [Path::new("src/old/gone.rs")]);
    assert!(!dir.join("src/old").exists());
}

#[test]
fn a_foreign_file_stops_the_run_before_anything_is_written() {
    let dir = scratch("writer_foreign");
    let writer = CrateWriter::new(&dir);
    let _first = writer.write(&files(""), &provenance("t1")).unwrap();
    std::fs::write(dir.join("src/hand.rs"), "fn hand() {}\n").unwrap();
    let error = writer
        .write(&files("/// g.\npub fn g() {}\n"), &provenance("t2"))
        .unwrap_err();
    assert!(
        matches!(&error, GenError::NotGenerated(path) if path.ends_with("src/hand.rs")),
        "{error}"
    );
    assert!(read(&dir, "src/lib.rs").contains("// Generated:  t1\n"));
    assert!(dir.join("src/hand.rs").exists());
}

#[test]
fn stage_replaces_an_old_staging_folder() {
    let dir = scratch("writer_staging");
    std::fs::create_dir_all(dir.join(".staging/src")).unwrap();
    std::fs::write(dir.join(".staging/src/left.rs"), "left\n").unwrap();
    let writer = CrateWriter::new(&dir);
    let staging = writer.stage(&files(""), &provenance("t1")).unwrap();
    assert_eq!(writer.dir(), dir);
    assert!(!staging.join("src/left.rs").exists());
    assert!(staging.join("src/a.rs").exists());
}

#[test]
fn reports_code_rustfmt_rejects_and_leaves_no_staging_folder() {
    let dir = scratch("writer_rustfmt");
    let broken = [GeneratedFile::new("src/lib.rs", "fn (\n".to_owned())];
    let error = CrateWriter::new(&dir)
        .write(&broken, &provenance("t1"))
        .unwrap_err();
    assert!(matches!(error, GenError::Rustfmt(_)), "{error}");
    assert!(!dir.join(".staging").exists());
    assert!(!dir.join("src").exists());
}

#[test]
fn a_hand_written_manifest_stops_the_run() {
    let dir = scratch("writer_manifest");
    std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"mine\"\n").unwrap();
    let error = CrateWriter::new(&dir)
        .write(&files(""), &provenance("t1"))
        .unwrap_err();
    assert!(
        matches!(&error, GenError::NotGenerated(path) if path.ends_with("Cargo.toml")),
        "{error}"
    );
    assert_eq!(read(&dir, "Cargo.toml"), "[package]\nname = \"mine\"\n");
    assert!(!dir.join("src").exists());
}

#[test]
fn a_rustfmt_configuration_above_the_crate_changes_nothing() {
    let long = "/// g.\npub fn g(first_argument: u32, second_argument: u32, third_argument: u32) -> u32 {\n    first_argument + second_argument + third_argument\n}\n";
    let plain = scratch("writer_fmt_plain");
    let _plain = CrateWriter::new(&plain)
        .write(&files(long), &provenance("t1"))
        .unwrap();
    let parent = scratch("writer_fmt_configured");
    std::fs::write(
        parent.join("rustfmt.toml"),
        "max_width = 40\nhard_tabs = true\n",
    )
    .unwrap();
    let configured = parent.join("p");
    let _configured = CrateWriter::new(&configured)
        .write(&files(long), &provenance("t1"))
        .unwrap();
    assert_eq!(bodies(&configured), bodies(&plain));
    assert!(read(&plain, "src/lib.rs").contains(
        "pub fn g(first_argument: u32, second_argument: u32, third_argument: u32) -> u32 {"
    ));
    assert!(!configured.join(".staging").exists());
}

#[test]
fn writes_formats_and_removes_files_below_tests_as_below_src() {
    let dir = scratch("writer_tests_folder");
    let writer = CrateWriter::new(&dir);
    let mut with_tests = files("");
    with_tests.push(GeneratedFile::new("tests/mod.rs", "mod   b;\n".to_owned()));
    with_tests.push(GeneratedFile::new("tests/b.rs", "fn   b() {}\n".to_owned()));
    let _first = writer.write(&with_tests, &provenance("t1")).unwrap();
    let b = read(&dir, "tests/b.rs");
    assert!(b.contains("// Content:    sha256 "), "{b}");
    assert!(b.ends_with("\n\nfn b() {}\n"), "{b}");
    let report = writer.write(&files(""), &provenance("t2")).unwrap();
    assert_eq!(
        report.removed(),
        [Path::new("tests/b.rs"), Path::new("tests/mod.rs")]
    );
    assert_eq!(std::fs::read_dir(dir.join("tests")).unwrap().count(), 0);
    std::fs::write(dir.join("tests/hand.rs"), "fn hand() {}\n").unwrap();
    let error = writer.write(&files(""), &provenance("t3")).unwrap_err();
    assert!(
        matches!(&error, GenError::NotGenerated(path) if path.ends_with("tests/hand.rs")),
        "{error}"
    );
}
