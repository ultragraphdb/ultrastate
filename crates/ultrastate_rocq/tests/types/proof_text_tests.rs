// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_rocq::ProofText;

/// The file `proof.txt` with `text`, in a folder of its own named `name`.
fn written(name: &str, text: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("proof_texts")
        .join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("proof.txt");
    std::fs::write(&path, text).unwrap();
    path
}

fn refusal(name: &str, text: &str) -> String {
    let path = written(name, text);
    let error = ProofText::read(&path).unwrap_err();
    assert!(error.location().is_none());
    let prefix = format!("{}: ", path.display());
    error.what().strip_prefix(&prefix).unwrap().to_owned()
}

#[test]
fn test_read_gives_each_word() {
    let text = "# the proof\nmodule M\ninvariant Inv # the invariant\n\nproperty A\nproperty B\nconfiguration M.cfg\n";
    let proof = ProofText::read(&written("words", text)).unwrap();
    assert_eq!(proof.module(), "M");
    assert_eq!(proof.invariant(), "Inv");
    assert_eq!(proof.properties(), ["A", "B"]);
    assert_eq!(proof.configurations(), ["M.cfg"]);
}

#[test]
fn test_read_refuses_a_line_of_three_words() {
    let what = refusal("three", "module M N\n");
    assert_eq!(
        what,
        "the line \"module M N\", which is not a word and a name"
    );
}

#[test]
fn test_read_refuses_an_unknown_word() {
    assert_eq!(refusal("unknown", "lemma L\n"), "the unknown word lemma");
}

#[test]
fn test_read_refuses_a_name_twice() {
    let text = "module M\ninvariant I\nproperty A\nproperty A\nconfiguration C\n";
    assert_eq!(refusal("twice", text), "property A twice");
}

#[test]
fn test_read_refuses_two_modules_or_none() {
    let text = "module M\nmodule N\ninvariant I\nproperty A\nconfiguration C\n";
    assert_eq!(
        refusal("two_modules", text),
        "not exactly one module and one invariant"
    );
    let text_2 = "module M\nproperty A\nconfiguration C\n";
    assert_eq!(
        refusal("no_invariant", text_2),
        "not exactly one module and one invariant"
    );
}

#[test]
fn test_read_refuses_no_property_or_no_configuration() {
    let text = "module M\ninvariant I\nconfiguration C\n";
    assert_eq!(
        refusal("no_property", text),
        "no property or no configuration"
    );
    let text_2 = "module M\ninvariant I\nproperty A\n";
    assert_eq!(
        refusal("no_configuration", text_2),
        "no property or no configuration"
    );
}

#[test]
fn test_read_refuses_a_missing_file() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("proof_texts/absent/proof.txt");
    let error = ProofText::read(&path).unwrap_err();
    assert!(
        error.what().starts_with(&format!("{}: ", path.display())),
        "{error}"
    );
}
