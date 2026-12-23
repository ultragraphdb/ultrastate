// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{conjunction, defined, used};
use crate::types::doc::Doc;
use crate::types::ir::{Arm, Set, Term, Ty, UnionTy};
use crate::types::printer::{Piece, Printer, level};
use crate::types::schema::{Body, Constructor, Record};
use crate::types::translation::Translation;

/// The domains of records, messages and events, the local ones of a cluster, as propositions, and
/// the equality of nodes.
pub(super) fn text(translation: &Translation, printer: &Printer<'_>) -> String {
    let schema = &translation.schema;
    let mut out = "(* The domains of the fields. *)\n".to_owned();
    for record in &schema.records {
        out.push_str(&defined(
            &format!("{0}OK (a : {0}) : Prop", record.name),
            of_record(record, printer),
        ));
    }
    let messages: Vec<&Constructor> = schema.of(UnionTy::Message).collect();
    out.push_str(&defined(
        "MessageOK (m : Message) : Prop",
        of_union("m", &messages, None, printer),
    ));
    let events: Vec<&Constructor> = schema
        .of(UnionTy::Event)
        .filter(|event| translation.local_events.contains(&event.name))
        .collect();
    let other = if events.len() < schema.of(UnionTy::Event).count() {
        Some("False")
    } else {
        None
    };
    let name = if translation.cluster.is_some() {
        "LocalEventOK"
    } else {
        "EventOK"
    };
    out.push_str(&defined(
        &format!("{name} (e : Event) : Prop"),
        of_union("e", &events, other, printer),
    ));
    if let Some(node) = schema.record("Node") {
        out.push_str(
            "(* Equality of nodes: field by field, a function's values on its domain. *)\n",
        );
        let equal = node.fields.iter().map(|field| {
            printer.equation(
                &field.ty,
                &of("a", &field.projection),
                &of("b", &field.projection),
            )
        });
        out.push_str(&defined(
            "NodeEq (a b : Node) : Prop",
            conjunction(equal.collect()),
        ));
    }
    out
}

fn of(record: &str, projection: &str) -> Term {
    Term::Field(projection.to_owned(), Box::new(Term::name(record)))
}

/// The domains of the fields. A value beside the record set that one truth value tells apart
/// gives an implication: the field `{TRUE}` is `FALSE` in it alone.
fn of_record(record: &Record, printer: &Printer<'_>) -> Doc {
    let sets = record
        .fields
        .iter()
        .map(|field| Term::is_in(of("a", &field.projection), field.set.clone()));
    let sets: Vec<Term> = sets.collect();
    if record.others.is_empty() {
        let parts = sets
            .iter()
            .map(|set| printer.proposition(set))
            .filter(|part| !part.is_true());
        return conjunction(parts.collect());
    }
    let [other] = record.others.as_slice() else {
        let mut whole = vec![Term::and(sets)];
        let ty = Ty::Record(record.name.clone());
        whole.extend(
            record
                .others
                .iter()
                .map(|other| Term::eq(ty.clone(), Term::name("a"), other.clone())),
        );
        return printer.proposition(&Term::or(whole)).at(level::OPEN);
    };
    let ty = Ty::Record(record.name.clone());
    let equal = Term::eq(ty, Term::name("a"), other.clone());
    let told = record.fields.iter().enumerate().find(|(at, field)| {
        field.set == Set::Values(vec![Term::Bool(true)], Ty::Bool)
            && made(printer, other).and_then(|values| values.get(*at)) == Some(&Term::Bool(false))
    });
    let Some((_, told)) = told else {
        return printer
            .proposition(&Term::or(vec![equal, Term::and(sets)]))
            .at(level::OPEN);
    };
    let flag = of("a", &told.projection);
    let rest = record.fields.iter().filter(|field| field.name != told.name);
    let others = rest
        .map(|field| Term::is_in(of("a", &field.projection), field.set.clone()))
        .collect();
    let parts = [
        Term::implies(flag.clone(), Term::and(others)),
        Term::implies(Term::not(flag), equal),
    ];
    conjunction(parts.iter().map(|part| printer.proposition(part)).collect())
}

/// The values of the fields of `term`, a record written as one or a definition without
/// parameters that is one.
fn made<'t>(printer: &'t Printer<'_>, term: &'t Term) -> Option<&'t Vec<Term>> {
    match term {
        Term::Make(_, values) => Some(values),
        Term::Name(name) => {
            let found = printer
                .schema
                .definitions
                .iter()
                .find(|known| known.name == *name);
            match &found?.body {
                Body::Term(body) => made(printer, body),
                Body::Set(..) => None,
            }
        }
        Term::Int(_)
        | Term::Bool(_)
        | Term::Str(_)
        | Term::LetRef(_)
        | Term::Let(..)
        | Term::Call(..)
        | Term::OfState(..)
        | Term::Var(_)
        | Term::Arith(..)
        | Term::Neg(_)
        | Term::Lt(..)
        | Term::Le(..)
        | Term::Eq(..)
        | Term::Not(_)
        | Term::And(_)
        | Term::Or(_)
        | Term::Implies(..)
        | Term::If(..)
        | Term::Match(..)
        | Term::Field(..)
        | Term::Tagged(..)
        | Term::OfMessage(_)
        | Term::Index(..)
        | Term::Lambda(..)
        | Term::Update(..)
        | Term::Characteristic(_)
        | Term::In(..)
        | Term::Subset(..)
        | Term::All(..)
        | Term::Exists(..)
        | Term::AllOf(..)
        | Term::ExistsOf(..)
        | Term::Choose(..)
        | Term::Card(..)
        | Term::Majority(..)
        | Term::Sequence(_)
        | Term::Len(_)
        | Term::Concat(..)
        | Term::At(..)
        | Term::SequenceOf(..)
        | Term::Tuple(_)
        | Term::Component(..) => None,
    }
}

/// The domains of the fields of each of `items`, and `other` for the other constructors.
fn of_union(on: &str, items: &[&Constructor], other: Option<&str>, printer: &Printer<'_>) -> Doc {
    let mut arms = Vec::new();
    for item in items {
        let binders: Vec<String> = (1..=item.fields.len()).map(|n| format!("a{n}")).collect();
        let sets = item.fields.iter().zip(&binders);
        let parts: Vec<Piece> = sets
            .map(|((_, set), name)| printer.chosen(name, set))
            .collect();
        let parts: Vec<Piece> = parts.into_iter().filter(|part| !part.is_true()).collect();
        let terms = item
            .fields
            .iter()
            .zip(&binders)
            .filter(|((_, set), name)| !printer.chosen(name, set).is_true());
        let named = Term::Tuple(terms.map(|(_, name)| Term::name(name)).collect());
        let binders = used(&binders, &named);
        let arm = Arm {
            constructor: item.name.clone(),
            binders,
            body: named,
        };
        arms.push((
            arm,
            Piece {
                doc: conjunction(parts),
                level: level::AND,
            },
        ));
    }
    let arms = arms
        .iter()
        .map(|(arm, piece)| (arm, piece.clone()))
        .collect();
    printer
        .match_with(&Term::name(on), arms, other.map(Piece::atom))
        .doc
}
