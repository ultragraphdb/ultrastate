// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::Example;

fn lemmas(paths: &[String], attempt: &str) -> usize {
    paths
        .iter()
        .filter(|path| path.starts_with(attempt))
        .count()
}

#[test]
fn test_a_lemma_per_conjunct_and_kind() {
    let paths = Example::new("lemma_count").paths();
    // Nine conjuncts at first and at six kinds of steps, and two properties.
    assert_eq!(lemmas(&paths, "attempt1/"), 9 + 9 * 6 + 2);
    assert_eq!(lemmas(&paths, "attempt2/"), 9 * 6);
}

#[test]
fn test_the_attempts_differ_in_what_they_assume() {
    let example = Example::new("lemma_attempts");
    let first = example.text("attempt1/L_Inv_2_TimeoutNow.v");
    let second = example.text("attempt2/L_Inv_2_TimeoutNow.v");
    assert!(
        first.contains("TypeOK_nodes st -> TypeOK_net st"),
        "{first}"
    );
    assert!(first.contains("Inv_2 st ->"), "{first}");
    assert!(!first.contains("Invariant"), "{first}");
    assert!(second.contains("Invariant st ->"), "{second}");
    for text in [&first, &second] {
        assert!(text.contains("-> Inv_2 st'."), "{text}");
    }
}

#[test]
fn test_a_file_by_hand_replaces_the_attempts() {
    let example = Example::new("lemma_by_hand").file("hand/L_Inv_2_TimeoutNow.v", "");
    let paths = example.paths();
    assert!(
        !paths
            .iter()
            .any(|path| path.ends_with("L_Inv_2_TimeoutNow.v"))
    );
    assert_eq!(lemmas(&paths, "attempt2/"), 9 * 6 - 1);
    assert!(example.text("Safety.v").contains("L_Inv_2_TimeoutNow"));
}

#[test]
fn test_a_file_by_hand_that_proves_no_lemma_is_refused() {
    let refusal = Example::new("lemma_unknown")
        .file("hand/L_Gone_1_TimeoutNow.v", "")
        .refusal();
    assert!(
        refusal.contains("hand/L_Gone_1_TimeoutNow.v, the name of no lemma"),
        "{refusal}"
    );
}

#[test]
fn test_another_file_in_hand_is_refused() {
    let refusal = Example::new("lemma_other")
        .file("hand/notes.txt", "")
        .refusal();
    assert!(
        refusal.contains("notes.txt, which is no file of a lemma"),
        "{refusal}"
    );
}
