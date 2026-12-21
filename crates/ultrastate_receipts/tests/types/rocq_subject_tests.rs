// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::RocqSubject;

fn lemma(name: &str, file: &str) -> RocqSubject {
    let (name, file) = (name.to_owned(), file.to_owned());
    RocqSubject::Lemma { name, file }
}

fn theorem(name: &str) -> RocqSubject {
    let (name, file) = (name.to_owned(), "S.v".to_owned());
    RocqSubject::Theorem { name, file }
}

#[test]
fn a_record_holds_one_comparison_one_theorem_and_each_lemma_once() {
    let comparison = |count| RocqSubject::Comparison(vec![("Step".to_owned(), count)]);
    assert!(comparison(1).replaces(&comparison(2)));
    assert!(theorem("a").replaces(&theorem("b")));
    assert!(lemma("L", "1.v").replaces(&lemma("L", "2.v")));
    assert!(!lemma("L", "1.v").replaces(&lemma("M", "1.v")));
    assert!(!lemma("a", "S.v").replaces(&theorem("a")));
    assert!(!theorem("a").replaces(&lemma("a", "S.v")));
    assert!(!comparison(1).replaces(&theorem("a")));
}

#[test]
fn the_file_that_proved_it() {
    assert_eq!(lemma("L", "hand/L.v").file(), Some("hand/L.v"));
    assert_eq!(theorem("a").file(), Some("S.v"));
    assert_eq!(RocqSubject::Comparison(Vec::new()).file(), None);
}
