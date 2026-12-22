// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Kind, Proof, filled, head};
use crate::types::generated_file::GeneratedFile;
use crate::types::invariant::Conjunct;

/// The names of the lemmas: each conjunct holds at first, each kind of step keeps it, and the
/// invariant implies each property.
pub(super) fn names(proof: &Proof<'_>) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for conjunct in proof.conjuncts() {
        names.push(initial(conjunct));
    }
    for conjunct in proof.conjuncts() {
        names.extend(proof.kinds.iter().map(|kind| kept(conjunct, kind)));
    }
    let properties = proof.translation.properties.iter();
    names.extend(properties.map(|property| implied(property)));
    names
}

/// The name of the lemma that `conjunct` holds of the initial states.
pub(super) fn initial(conjunct: &Conjunct) -> String {
    format!("I_{}", conjunct.name)
}

/// The name of the lemma that steps of the kind `kind` keep `conjunct`.
pub(super) fn kept(conjunct: &Conjunct, kind: &Kind) -> String {
    format!("L_{}_{}", conjunct.name, kind.name)
}

/// The name of the lemma that the invariant implies `property`.
pub(super) fn implied(property: &str) -> String {
    format!("P_{property}")
}

/// The attempts at each lemma: the first assumes the types and the conjunct itself, the second
/// the whole invariant. A property has one attempt.
pub(super) fn attempts(proof: &Proof<'_>) -> Vec<GeneratedFile> {
    let mut files = Vec::new();
    let all = proof.names();
    for conjunct in proof.conjuncts() {
        let name = initial(conjunct);
        let text = format!(
            "{}Lemma {name} : forall C : Constants, Assumptions -> forall st, Init st -> {1} st.\n\
             Proof. intros. unfold Assumptions, Init, {1} in *. crush. Qed.\n",
            head(&["Spec", "Terms", "Crush", &conjunct.name]),
            conjunct.name
        );
        files.push(GeneratedFile::new(&format!("attempt1/{name}.v"), text));
    }
    for conjunct in proof.conjuncts() {
        let typing = proof.conjuncts().iter().filter(|known| known.is_typing);
        let mut own: Vec<&str> = typing.map(|known| known.name.as_str()).collect();
        if !conjunct.is_typing {
            own.push(&conjunct.name);
        }
        let assumed: Vec<String> = own.iter().map(|name| format!("{name} st")).collect();
        for kind in &proof.kinds {
            let name = kept(conjunct, kind);
            let first = step(proof, conjunct, kind, &own, &assumed.join(" -> "));
            files.push(GeneratedFile::new(&format!("attempt1/{name}.v"), first));
            let mut whole = vec!["Invariant"];
            whole.extend(&all);
            let second = step(proof, conjunct, kind, &whole, "Invariant st");
            files.push(GeneratedFile::new(&format!("attempt2/{name}.v"), second));
        }
    }
    for property in &proof.translation.properties {
        let name = implied(property);
        let mut known = vec!["Spec", "Terms", "Crush", "Inv"];
        known.extend(&all);
        let mut unfolded = vec!["Invariant"];
        unfolded.extend(&all);
        let text = format!(
            "{}Lemma {name} : forall C : Constants, Assumptions ->\n  \
             forall st, Invariant st -> {property} st.\n\
             Proof.\n  intros C HA st H. unfold {property}.\n{}\n  \
             apart H. first [ regroup | unfold Assumptions in *; crush ].\nQed.\n",
            head(&known),
            filled("  unfold", &unfolded, ",", " in *.")
        );
        files.push(GeneratedFile::new(&format!("attempt1/{name}.v"), text));
    }
    files
}

/// The text of the lemma that a step of the kind `kind` keeps `conjunct`, where the definitions
/// `known` state what is `assumed`.
fn step(
    proof: &Proof<'_>,
    conjunct: &Conjunct,
    kind: &Kind,
    known: &[&str],
    assumed: &str,
) -> String {
    let mut imports = vec!["Spec", "Terms", "Crush"];
    imports.extend(
        known
            .iter()
            .map(|name| if *name == "Invariant" { "Inv" } else { name }),
    );
    let unfolded = filled("  unfold", known, ",", " in *.");
    let mut args: String = kind.args.iter().map(|arg| format!(" {arg}")).collect();
    args.insert(0, 'p');
    format!(
        "{}Lemma {} : forall C : Constants, Assumptions -> forall st st' {args},\n  \
         {assumed} ->\n  {} -> {} -> Moves p ({}) st st' -> {} st'.\n\
         Proof.\n  intros. begin_step.\n{unfolded}\n  crush.\nQed.\n",
        head(&imports),
        kept(conjunct, kind),
        proof.is_node,
        kind.premise,
        kind.event,
        conjunct.name,
    )
}
