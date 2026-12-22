// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_rocq::Translation;

use crate::utils_tests::{Example, timers_rocq};

/// The text of the file `path` generated from the table of timers.
fn text(path: &str) -> String {
    let files = Translation::read(&timers_rocq()).unwrap().files().unwrap();
    let found = files.iter().find(|file| file.path() == Path::new(path));
    found.unwrap().text().to_owned()
}

#[test]
fn test_a_lemma_of_a_machine_speaks_of_its_event_alone() {
    let lemma = text("attempt1/L_Inv_3_Arm.v");
    assert!(lemma.contains("forall st st' a1 a2,"), "{lemma}");
    assert!(
        lemma.contains("Slot a1 /\\ 0 <= a2 <= MaxTime -> Take (Arm a1 a2) st st' -> Inv_3 st'."),
        "{lemma}"
    );
}

#[test]
fn test_a_lemma_of_a_cluster_speaks_of_the_node_too() {
    let lemma = Example::new("kind_cluster").text("attempt1/L_Inv_2_Abort.v");
    assert!(lemma.contains("forall st st' p,"), "{lemma}");
    assert!(
        lemma.contains("Server p -> True -> Moves p (Abort"),
        "{lemma}"
    );
}

#[test]
fn test_the_steps_of_a_machine_are_its_events() {
    let safety = text("Safety.v");
    assert!(safety.contains("intros st st' HI [e [He HT]]."), "{safety}");
    assert_eq!(safety.matches("Lemma step_").count(), 3, "{safety}");
    let crush = text("Crush.v");
    assert!(crush.contains("Ltac is_set R := fail."), "{crush}");
    assert!(crush.contains("unfold Assumptions, Take in *."), "{crush}");
    assert!(!text("Terms.v").contains("Moves"));
}
