// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The files the gate writes itself: each states what a claim says, proves it by what the proof
//! holds, and prints the axioms that the proof rests on.
//!
//! A statement stands before the file that proves it is loaded, so nothing in that file can
//! change what the statement means. Rocq refuses a probe whose statement the proof does not have.

mod equivalences;
mod executable;
mod lemma;
mod printed_state;
mod same_safety;
mod spec_text;
mod verdict;

pub(super) use equivalences::equivalences;
pub(super) use executable::executable;
pub(super) use lemma::{lemma, own_lemma};
pub(super) use printed_state::{parse as parse_printed_state, probe_text as printed_state_probe};
pub(crate) use verdict::{listed, Verdict};

/// What prints the axioms of `term`: every name in full, each type on one line.
fn printed(term: &str) -> String {
    format!(
        "Set Printing Fully Qualified.\nSet Printing Width 100000.\nSet Printing Depth 100000.\n\
         Print Assumptions {term}.\n"
    )
}

/// The probe of the theorems: every reachable state has each of `properties`, for every value of
/// the constants that the specification's assumptions allow.
pub(super) fn theorems(properties: &[String]) -> String {
    let mut text = "From UltraState Require Cluster.\nFrom Proof Require Spec.\n".to_owned();
    for property in properties {
        text.push_str(&format!(
            "Definition stated_{property} : Prop :=\n  \
             forall C : Proof.Spec.Constants, Proof.Spec.Assumptions ->\n  \
             forall st, UltraState.Cluster.Reachable Proof.Spec.Init Proof.Spec.Next st ->\n  \
             Proof.Spec.{property} st.\n"
        ));
    }
    text.push_str("From Proof Require Safety.\n");
    for property in properties {
        text.push_str(&format!(
            "Definition proved_{property} : stated_{property} := @Proof.Safety.{property}_safe.\n"
        ));
    }
    let proved: Vec<String> = properties
        .iter()
        .map(|property| format!("proved_{property}"))
        .collect();
    text.push_str(&format!(
        "Definition proved := ({}, tt).\n",
        proved.join(", ")
    ));
    text + &printed("proved")
}

/// The probe of the witness: some values of the constants satisfy the assumptions, and with them
/// a state is reachable that is no initial one.
pub(super) fn witness() -> String {
    let text = "\
From UltraState Require Cluster.
From Proof Require Spec.
Definition stated : Prop :=
  exists (C : Proof.Spec.Constants) (st : Proof.Spec.State), Proof.Spec.Assumptions /\\
    UltraState.Cluster.Reachable Proof.Spec.Init Proof.Spec.Next st /\\ ~ Proof.Spec.Init st.
From Proof Require Witness.
Definition proved : stated := @Proof.Witness.witness.
";
    text.to_owned() + &printed("proved")
}

/// The probe of the case file `name`: all its cases agree. It counts them.
pub(super) fn cases(name: &str) -> String {
    format!(
        "From Cases Require {name}.\n\
         Definition proved : Cases.{name}.all_cases = true := Cases.{name}.agree.\n{}\
         Eval lazy in (Corelib.Init.Datatypes.length\n  \
         (List.concat Cases.{name}.checked')).\n",
        printed("proved")
    )
    .replacen("From Cases", "From Stdlib Require List.\nFrom Cases", 1)
}
