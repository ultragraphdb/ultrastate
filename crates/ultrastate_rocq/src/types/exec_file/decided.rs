// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

use crate::types::ir::Term;
use crate::types::ir::Ty;
use crate::types::library::uses;
use crate::types::printer::{Printer, level};
use crate::types::schema::{Body, Definition};
use crate::types::spec_file::defined;
use crate::types::translation::Translation;

/// The properties and the definitions they use as functions to truth values, and the proofs
/// that these decide them.
pub(super) fn text(translation: &Translation, printer: &Printer<'_>) -> String {
    let used = used(translation);
    let mut names: Vec<&str> = translation
        .variables
        .iter()
        .map(|variable| variable.name.as_str())
        .collect();
    names.push("den");
    let names = names.join(" ");
    let mut out = "(* The properties, decided. *)\n".to_owned();
    let mut lemmas: Vec<String> = Vec::new();
    for definition in translation
        .schema
        .definitions
        .iter()
        .filter(|item| used.contains(&item.name))
    {
        let name = &definition.name;
        printer.at(&definition.place);
        let text = one(definition, printer);
        out.push_str(&text);
        printer.at_none();
        if !is_decided(definition) {
            continue;
        }
        let mut parameters: String = definition
            .parameters
            .iter()
            .map(|(parameter, _)| format!(" {parameter}"))
            .collect();
        if let Body::Set(x, _) = &definition.body {
            parameters.push(' ');
            parameters.push_str(x);
        }
        let mut known: String = lemmas
            .iter()
            .map(|lemma| format!("apply {lemma}_ok | "))
            .collect();
        if uses(&text, "nilb") {
            known.push_str("apply d_nil | apply d_nil_left | ");
        }
        out.push_str(&format!(
            "Theorem {name}_ok : forall sx{parameters}, decides ({name} (den sx){parameters}) ({name}X sx{parameters}).\n\
             Proof. intros. unfold {name}, {name}X. cbn [{names}]. decide_by ltac:(first [ {known}equal ]). Qed.\n"
        ));
        lemmas.push(name.clone());
    }
    let assumed = printer.program(&Term::and(translation.assumptions.clone()));
    out.push_str(&defined("AssumptionsX : bool", assumed.at(level::OPEN)));
    out.push_str("Theorem Assumptions_ok : decides Assumptions AssumptionsX.\n");
    out.push_str("Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.\n");
    out
}

/// Whether `definition` is a proposition on the state.
fn is_decided(definition: &Definition) -> bool {
    matches!(definition.body, Body::Set(..)) || definition.result == Ty::Bool
}

/// The names of the definitions over the state that the properties use.
fn used(translation: &Translation) -> BTreeSet<String> {
    let mut used: BTreeSet<String> = translation.properties.iter().cloned().collect();
    for definition in translation.schema.definitions.iter().rev() {
        if !used.contains(&definition.name) {
            continue;
        }
        let mut found = Vec::new();
        let mut look = |term: &Term| collect(term, &mut found);
        match &definition.body {
            Body::Term(term) => look(term),
            Body::Set(_, set) => set.each(&mut look),
        }
        used.extend(found);
    }
    used
}

fn collect(term: &Term, found: &mut Vec<String>) {
    if let Term::OfState(name, _) = term {
        found.push(name.clone());
    }
    term.each(&mut |inner| collect(inner, found));
}

fn one(definition: &Definition, printer: &Printer<'_>) -> String {
    let mut head = format!("{}X (sx : StateX)", definition.name);
    for (name, ty) in &definition.parameters {
        head.push_str(&format!(" ({name} : {})", printer.ty(ty, false)));
    }
    let body = match &definition.body {
        Body::Set(x, set) => {
            head.push_str(&format!(" ({x} : Z) : bool"));
            printer.has(&Term::name(x), set)
        }
        Body::Term(term) => {
            head.push_str(&format!(" : {}", printer.ty(&definition.result, false)));
            printer.program(term)
        }
    };
    defined(&head, body.at(level::OPEN))
}
