// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Proof, filled, head};
use crate::types::invariant::Conjunct;
use crate::types::printer::level;
use crate::types::schema::Definition;
use crate::types::spec_file::{defined, kept_folded, listed, machine};

/// `Terms.v`: a step of a cluster without its guard, and the definitions that only the invariant
/// uses. A step of a single machine has no guard.
pub(super) fn terms(proof: &Proof<'_>) -> String {
    let translation = proof.translation;
    let own: Vec<&Definition> = translation.invariant.definitions.iter().collect();
    let mut out = head(&["Spec"]);
    out.push_str("Section Terms.\nContext {C : Constants}.\n");
    if let Some(cluster) = &translation.cluster {
        out.push_str("(* A step without its guard, which no lemma needs. *)\n");
        out.push_str(&defined(
            "Moves (p : Z) (e : Event) (st st' : State) : Prop",
            machine::step(translation, cluster, proof.printer, &[]),
        ));
        out.push_str(
            "Lemma take_moves : forall p e st st', Take p e st st' -> Moves p e st st'.\n\
             Proof. intros p e st st' [_ H]. exact H. Qed.\n",
        );
    }
    if !own.is_empty() {
        out.push('\n');
        out.push_str(&listed(proof.printer, &own));
    }
    out.push_str("End Terms.\n");
    out.push_str(&kept_folded(&own));
    out
}

/// The file of one conjunct.
pub(super) fn conjunct(proof: &Proof<'_>, conjunct: &Conjunct) -> String {
    let head_ = format!("{} {{C : Constants}} (st : State) : Prop", conjunct.name);
    let body = proof.printer.proposition(&conjunct.term).at(level::OPEN);
    head(&["Spec", "Terms"]) + &defined(&head_, body)
}

/// `Inv.v`: the conjunction of the conjuncts.
pub(super) fn invariant(proof: &Proof<'_>) -> String {
    let names = proof.names();
    let mut imports = vec!["Spec"];
    imports.extend(&names);
    let of_state: Vec<String> = names.iter().map(|name| format!("{name} st")).collect();
    let of_state: Vec<&str> = of_state.iter().map(String::as_str).collect();
    let definition = filled(
        "Definition Invariant {C : Constants} (st : State) : Prop :=",
        &of_state,
        " /\\",
        ".",
    );
    format!(
        "{}(* The whole invariant. *)\n{definition}\n",
        head(&imports)
    )
}
