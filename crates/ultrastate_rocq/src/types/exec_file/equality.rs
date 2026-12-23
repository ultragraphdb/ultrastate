// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::doc::Doc;
use crate::types::ir::{Term, Ty, UnionTy};
use crate::types::printer::{Printer, level};
use crate::types::spec_file::defined;
use crate::types::translation::Translation;

/// The functions that decide equality, and that they do.
pub(super) fn text(translation: &Translation, printer: &Printer<'_>) -> String {
    let schema = &translation.schema;
    let mut out = String::new();
    let mut lemmas = String::new();
    let mut known: Vec<String> = Vec::new();
    for enumeration in &schema.enumerations {
        lemmas.push_str(&lemma(&enumeration.name, "decide_constructors."));
        known.push(enumeration.name.clone());
    }
    for record in schema
        .records
        .iter()
        .filter(|record| !schema.has_function(&Ty::Record(record.name.clone())))
    {
        let proof = format!(
            "unfold {}_eqb. decide_fields ltac:({}).",
            record.name,
            known_equal(&known)
        );
        lemmas.push_str(&lemma(&record.name, &proof));
        known.push(record.name.clone());
    }
    if let Some(node) = schema.record("Node") {
        if schema.has_function(&Ty::Record("Node".to_owned())) {
            let equal = node.fields.iter().map(|field| {
                let of = |record: &str| {
                    Term::Field(field.projection.clone(), Box::new(Term::name(record)))
                };
                Term::eq(field.ty.clone(), of("a"), of("b"))
            });
            let body = printer.right(&equal.collect::<Vec<_>>());
            out.push_str(&defined(
                "Node_eqb (a b : Node) : bool",
                body.at(level::OPEN),
            ));
        }
        lemmas.push_str("Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).\n");
        let equal = known_equal(&known);
        lemmas.push_str(&format!(
            "Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:({equal}). Qed.\n"
        ));
    }
    out.push_str(&messages(translation, printer));
    lemmas.push_str(&lemma(
        "Message",
        &format!("decide_fields ltac:({}).", known_equal(&known)),
    ));
    known.push("Message".to_owned());
    out.push('\n');
    out.push_str(&lemmas);
    out.push_str(&format!("Ltac equal := {}.\n", known_equal(&known)));
    out
}

/// The lemma that `<name>_eqb` decides equality.
fn lemma(name: &str, proof: &str) -> String {
    format!(
        "Lemma {name}_eqb_ok : forall a b, decides (a = b) ({name}_eqb a b).\nProof. {proof} Qed.\n"
    )
}

/// The tactic that applies one of those lemmas.
fn known_equal(names: &[String]) -> String {
    let mut parts: Vec<String> = names
        .iter()
        .map(|name| format!("apply {name}_eqb_ok"))
        .collect();
    parts.extend(["apply d_pair".to_owned(), "apply d_list".to_owned()]);
    format!("first [ {} ]", parts.join(" | "))
}

/// `Message_eqb`, constructor by constructor.
fn messages(translation: &Translation, printer: &Printer<'_>) -> String {
    let schema = &translation.schema;
    let mut rows = vec![Doc::text("match a, b with")];
    let count = schema.of(UnionTy::Message).count();
    for message in schema.of(UnionTy::Message) {
        let names = |letter: &str| -> Vec<String> {
            (1..=message.fields.len())
                .map(|n| format!("{letter}{n}"))
                .collect()
        };
        let (left, right) = (names("a"), names("b"));
        let pairs = message.fields.iter().zip(left.iter().zip(&right));
        let equal =
            pairs.map(|((_, set), (a, b))| Term::eq(set.element(), Term::name(a), Term::name(b)));
        let equal: Vec<Term> = equal.collect();
        let body = if equal.is_empty() {
            Doc::text("true")
        } else {
            printer.right(&equal).at(level::OPEN)
        };
        let head = format!(
            "| {0} {1}, {0} {2} =>",
            message.name,
            left.join(" "),
            right.join(" ")
        );
        rows.push(Doc::Line);
        rows.push(Doc::group(vec![
            Doc::text(&head),
            Doc::indent(vec![Doc::Break, body]),
        ]));
    }
    if count > 1 {
        rows.extend([Doc::Line, Doc::text("| _, _ => false")]);
    }
    rows.extend([Doc::Line, Doc::text("end")]);
    defined("Message_eqb (a b : Message) : bool", Doc::Row(rows))
}
