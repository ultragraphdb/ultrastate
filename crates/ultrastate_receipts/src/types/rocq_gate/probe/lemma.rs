// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::printed;
use super::spec_text::SpecText;

/// The probe of the lemma `name` of a specification written in Rocq, whose lemmas have names and
/// statements of their own: the file of that name proves a proposition of that name.
pub(in crate::types::rocq_gate) fn own_lemma(name: &str) -> String {
    format!(
        "From Proof Require {name}.\n\
         Definition a_proof (P : Prop) (p : P) : P := p.\n\
         Definition proved := a_proof _ (@Proof.{name}.{name}).\n{}",
        printed("proved")
    )
}

/// The probe of the lemma `name` of the translated specification whose `Spec.v` is `spec`: it
/// states what `Safety.v` needs of the lemma, which its name says. `conjuncts` are the names of
/// the parts of the invariant and `properties` those to prove. An error for the name of no lemma.
///
/// | Name | Statement |
/// |---|---|
/// | `I_<Conjunct>` | the conjunct holds in the initial states |
/// | `L_<Conjunct>_<Kind>` | a step of this kind, an event or the arrival of a message, from a state with the whole invariant leads to one with the conjunct |
/// | `P_<Property>` | the invariant implies the property |
pub(in crate::types::rocq_gate) fn lemma(
    name: &str,
    spec: &str,
    conjuncts: &[String],
    properties: &[String],
) -> Result<String, String> {
    let (needed, statement, proof) = if let Some(conjunct) = name.strip_prefix("I_") {
        known(conjunct, conjuncts, name)?;
        let statement = format!("forall st, Init st -> {conjunct} st");
        (format!("Spec {conjunct}"), statement, exact(name))
    } else if let Some(property) = name.strip_prefix("P_") {
        known(property, properties, name)?;
        let statement = format!("forall st, Invariant st -> {property} st");
        ("Spec Inv".to_owned(), statement, exact(name))
    } else {
        let parts = name.strip_prefix("L_").and_then(|rest| {
            // The longest conjunct, where the name of one begins with that of another.
            conjuncts
                .iter()
                .filter_map(|each| Some((each, rest.strip_prefix(each.as_str())?)))
                .filter_map(|(each, kind)| Some((each, kind.strip_prefix('_')?)))
                .max_by_key(|(each, _)| each.len())
        });
        let (conjunct, kind) = parts.ok_or_else(|| no_lemma(name))?;
        let (statement, proof) = kept(name, &SpecText::new(spec), conjunct, kind)?;
        // Every conjunct, so that the parts of the invariant have their short names.
        (
            format!("Spec Terms {} Inv", conjuncts.join(" ")),
            statement,
            proof,
        )
    };
    Ok(format!(
        "From UltraState Require Import Cluster.\nFrom Proof Require Import {needed}.\n\
         Definition stated : Prop := forall C : Constants, Assumptions ->\n  {statement}.\n\
         From Proof Require {name}.\n\
         Lemma proved : stated.\nProof.\n  unfold stated. {proof}\nQed.\n{}",
        printed("proved")
    ))
}

/// The proof of a statement that the lemma `name` has word for word.
fn exact(name: &str) -> String {
    format!("exact (@Proof.{name}.{name}).")
}

fn known(part: &str, names: &[String], lemma: &str) -> Result<(), String> {
    if names.iter().any(|name| name == part) {
        Ok(())
    } else {
        Err(no_lemma(lemma))
    }
}

fn no_lemma(name: &str) -> String {
    format!("{name} is the name of no lemma of the generated proof")
}

/// That a step of the kind `kind` keeps `conjunct`, and its proof by the lemma `name`, whose
/// hypotheses are conjuncts of the invariant and those of the step.
fn kept(
    name: &str,
    spec: &SpecText,
    conjunct: &str,
    kind: &str,
) -> Result<(String, String), String> {
    let unread = || "Spec.v has no Next as rocq_gen writes it".to_owned();
    let is_node = spec.is_node().ok_or_else(unread)?;
    let network = spec.network().ok_or_else(unread)?;
    let is_message = spec.arguments("Message", kind);
    let count = is_message
        .or_else(|| spec.arguments("Event", kind))
        .ok_or_else(|| no_lemma(name))?;
    let args: String = (1..=count).map(|n| format!(" a{n}")).collect();
    let (premise, event) = if is_message.is_some() {
        let message = format!("({kind}{args})");
        let premise = format!("{network} st {message} -> to_of {message} = p");
        (premise, format!("(of_message {message})"))
    } else {
        let event = format!("({kind}{args})");
        (format!("LocalEventOK {event}"), event)
    };
    let statement = format!(
        "forall st st' p{args},\n  Invariant st -> {is_node} -> {premise} ->\n  \
         Take p {event} st st' -> {conjunct} st'"
    );
    let arrival = if is_message.is_some() {
        "intros Hm Ht HT. simpl in Ht. subst. simpl in HT."
    } else {
        "intros He HT. simpl in He."
    };
    let proof = format!(
        "intros C HA st st' p{args} HI Hp. {arrival}\n  \
         try contradiction; apply take_moves in HT; pose proof HI as H; unfold Invariant in H; apart H;\n  \
         eapply (@Proof.{name}.{name} C HA); [ .. | exact HT ]; eassumption."
    );
    Ok((statement, proof))
}
