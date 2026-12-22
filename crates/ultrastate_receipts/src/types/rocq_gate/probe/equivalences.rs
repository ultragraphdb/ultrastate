// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::printed;
use super::spec_text::{arrows, SpecText};

/// The probe of `Exec.v`: for every size, its initial state, its successors, its properties and
/// its assumptions, which the cases compute, are those of the `Spec.v` with the text `spec`; and
/// a state over lists stands for the state with the same values and the same elements.
pub(in crate::types::rocq_gate) fn equivalences(spec: &str, properties: &[String]) -> String {
    let spec = SpecText::new(spec);
    let mut stated = vec![
        (
            "Init (den initX) /\\ forall st, Init st -> Same st (den initX)".to_owned(),
            by("init_ok"),
        ),
        (
            "forall sx y, List.In y (nextX sx) -> Next (den sx) (den y)".to_owned(),
            by("next_sound"),
        ),
        (
            "forall sx st, Next (den sx) st -> exists y, List.In y (nextX sx) /\\ Same st (den y)"
                .to_owned(),
            by("next_complete"),
        ),
        (
            "decides Assumptions AssumptionsX".to_owned(),
            by("Assumptions_ok"),
        ),
        (
            "forall a b, decides (NodeEq a b) (Node_eqb a b)".to_owned(),
            by("NodeEq_ok"),
        ),
        (
            "forall a b, decides (a = b) (Message_eqb a b)".to_owned(),
            by("Message_eqb_ok"),
        ),
    ];
    for property in properties {
        stated.push((
            format!("forall sx, decides ({property} (den sx)) ({property}X sx)"),
            by(&format!("{property}_ok")),
        ));
    }
    for (name, ty) in spec.variables() {
        stated.extend(meaning(name, ty, spec.is_node()));
    }
    let mut text = "\
From Stdlib Require List.
From UltraState Require Import Finite Cluster.
From Proof Require Import Spec Exec.
"
    .to_owned();
    let mut names = Vec::new();
    for (at, (statement, proof)) in stated.iter().enumerate() {
        let name = format!("proved_{}", at + 1);
        text.push_str(&format!(
            "Lemma {name} : forall C : Constants,\n  {statement}.\nProof. {proof} Qed.\n"
        ));
        names.push(name);
    }
    text.push_str(&format!("Definition proved := ({}).\n", names.join(", ")));
    text + &printed("proved")
}

/// The proof of a statement by the theorem `name` of `Exec.v`.
fn by(name: &str) -> String {
    format!("intros C. exact Proof.Exec.{name}.")
}

/// What `den` and `Same` say of the variable `name` of the type `ty`, each with its proof. Of a
/// set below an index `Same` speaks on the index's domain alone, which is not stated here.
fn meaning(name: &str, ty: &str, is_node: Option<&str>) -> Vec<(String, String)> {
    let same = |statement: String| {
        let proof = "intros C a b H. unfold Same in H. apart H. assumption.";
        (
            format!("forall a b, Same a b -> {statement}"),
            proof.to_owned(),
        )
    };
    let reflexive = "intros. reflexivity.".to_owned();
    if !ty.ends_with("-> Prop") {
        let mut found = vec![(
            format!("forall sx, {name} (den sx) = {name}X sx"),
            reflexive,
        )];
        if let (true, Some(is_node)) = (ty == "Z -> Node", is_node) {
            found.push(same(format!(
                "forall p, {is_node} -> {name} a p = {name} b p"
            )));
        }
        return found;
    }
    let indices: String = (1..arrows(ty)).map(|n| format!(" i{n}")).collect();
    let mut found = vec![(
        format!(
            "forall sx{indices} y, {name} (den sx){indices} y <-> List.In y ({name}X sx{indices})"
        ),
        reflexive,
    )];
    if indices.is_empty() {
        found.push(same(format!("forall y, {name} a y <-> {name} b y")));
    }
    found
}
