// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::single;
use crate::types::doc::Doc;
use crate::types::ir::{Set, Term, Ty, UnionTy};
use crate::types::printer::{Piece, Printer, applied, level};
use crate::types::reader::Value;
use crate::types::spec_file::{defined, fields};
use crate::types::translation::{Cluster, Translation, Variable};

/// The states over lists, the events, the initial state, and the successors of one.
pub(super) fn text(translation: &Translation, printer: &Printer<'_>) -> String {
    let variables = &translation.variables;
    let items = variables.iter().map(|variable| {
        (
            format!("{}X", variable.name),
            printer.ty(&variable.ty, false),
        )
    });
    let mut out =
        "(* A state whose sets are lists, and the state of the specification it stands for. *)\n"
            .to_owned();
    out.push_str(&format!(
        "Record StateX := mkStateX {}.\n",
        fields(items.collect())
    ));
    let parts: Vec<String> = variables.iter().map(denoted).collect();
    out.push_str(&format!(
        "Definition den (sx : StateX) : State :=\n  mkState {}.\n",
        parts.join(" ")
    ));
    out.push_str("(* The same state: the same values and the same elements in each set. *)\n");
    let same: Vec<String> = variables
        .iter()
        .map(|variable| same(variable, printer))
        .collect();
    out.push_str(&format!(
        "Definition Same (a b : State) : Prop :=\n  {}.\n\n",
        same.join(" /\\\n  ")
    ));
    out.push_str(&events(translation, printer));
    let initial = variables
        .iter()
        .map(|variable| at_indices(variable, &variable.initial, printer))
        .collect();
    out.push_str(&defined(
        "initX : StateX",
        applied(Doc::text("mkStateX"), initial).doc,
    ));
    out.push_str(&match &translation.cluster {
        Some(cluster) => successors(translation, cluster, printer),
        None => single::successors(translation),
    });
    out
}

/// `(q0 q1 ...)` as the parameters of a function, or nothing.
fn over(indices: &[String]) -> String {
    indices.iter().map(|name| format!(" {name}")).collect()
}

/// What the lists of `variable` stand for.
fn denoted(variable: &Variable) -> String {
    let name = &variable.name;
    if !matches!(variable.held, Ty::SetOf(_)) {
        return format!("({name}X sx)");
    }
    let indices = over(&variable.indices);
    format!("(fun{indices} y => In y ({name}X sx{indices}))")
}

/// That `variable` is the same in `a` and `b`.
fn same(variable: &Variable, printer: &Printer<'_>) -> String {
    let (name, indices) = (&variable.name, over(&variable.indices));
    let mut text = String::new();
    for (index, domain) in variable.indices.iter().zip(&variable.domains) {
        let domain = printer
            .member(&Term::name(index), domain)
            .at(level::IMPLIES - 1)
            .render(0, 0);
        text.push_str(&format!("forall {index}, {domain} -> "));
    }
    if matches!(variable.held, Ty::SetOf(_)) {
        text.push_str(&format!(
            "forall y, {name} a{indices} y <-> {name} b{indices} y"
        ));
    } else {
        text.push_str(&format!("{name} a{indices} = {name} b{indices}"));
    }
    format!("({text})")
}

/// The local events of a cluster, or the events of a single machine, as a list.
fn events(translation: &Translation, printer: &Printer<'_>) -> String {
    let schema = &translation.schema;
    let mut parts = Vec::new();
    for event in schema
        .of(UnionTy::Event)
        .filter(|event| translation.local_events.contains(&event.name))
    {
        let names: Vec<String> = (1..=event.fields.len()).map(|n| format!("a{n}")).collect();
        let mut args = Vec::new();
        for ((_, set), name) in event.fields.iter().zip(&names) {
            let term = Term::name(name);
            args.push(if matches!(set, Set::Subsets(_)) {
                Term::Call("mem".to_owned(), vec![term])
            } else {
                term
            });
        }
        let one = Term::Sequence(vec![Term::Tagged(event.name.clone(), args)]);
        let mut text = printer.program(&one).doc.render(0, 0);
        for ((_, set), name) in event.fields.iter().zip(&names).rev() {
            let listed = printer.listed(set, name);
            if !listed.conditions.is_empty() {
                let _noted =
                    printer.refuse("an event with a field whose set is given by a condition");
            }
            text = format!(
                "flat_map (fun {name} => {text}) {}",
                listed.list.at(level::ARGUMENT).render(0, 0)
            );
        }
        parts.push(text);
    }
    let name = if translation.cluster.is_some() {
        "local_events"
    } else {
        "EventX"
    };
    format!(
        "Definition {name} : list Event :=\n  {}.\n\n",
        parts.join(" ++\n  ")
    )
}

/// `value` as the function of the indices of `variable`.
fn at_indices(variable: &Variable, value: &Value, printer: &Printer<'_>) -> Piece {
    let piece = match value {
        Value::Term(term, _) => printer.program(term),
        Value::Set(set) => printer.elements(set),
    };
    if variable.indices.is_empty() {
        return piece;
    }
    let head = Doc::text(&format!("fun{} =>", over(&variable.indices)));
    Piece::new(
        level::OPEN,
        vec![head, Doc::indent(vec![Doc::Break, piece.at(level::OPEN)])],
    )
}

fn successors(translation: &Translation, cluster: &Cluster, printer: &Printer<'_>) -> String {
    let (nodes, net) = (&translation.nodes, &cluster.net);
    let mut next = Vec::new();
    for variable in &translation.variables {
        next.push(if variable.name == *nodes {
            Piece {
                doc: Doc::text(&format!("upd ({nodes}X sx) p (node r)")),
                level: level::APPLICATION,
            }
        } else if variable.name == *net {
            Piece {
                doc: Doc::text(&format!("{net}X sx ++ out r")),
                level: level::APPEND,
            }
        } else if let Some(value) = &variable.update {
            at_indices(variable, value, printer)
        } else {
            printer.refuse("a variable that the action leaves unassigned")
        });
    }
    let state = applied(Doc::text("mkStateX"), next).doc;
    let rows = vec![
        Doc::text(&format!("let r := Step ({nodes}X sx p) e in")),
        Doc::Line,
        Doc::text(&format!("if {}", guard(translation, cluster))),
        Doc::Line,
        Doc::text("then ["),
        Doc::indent(vec![Doc::indent(vec![Doc::indent(vec![state])])]),
        Doc::text("]"),
        Doc::Line,
        Doc::text("else []"),
    ];
    let take = defined(
        "takeX (p : Z) (e : Event) (sx : StateX) : list StateX",
        Doc::Row(rows),
    );
    let count = if let Set::Members(_, k) = &cluster.node_ids {
        printer.program(k)
    } else {
        printer.refuse("nodes whose identities are no 0..(k - 1)")
    };
    let count = count.at(level::ARGUMENT).render(0, 0);
    format!(
        "{take}Definition nextX (sx : StateX) : list StateX :=\n  \
         successors {count} local_events of_message to_of {net}X takeX sx.\n"
    )
}

/// Whether the step `r` changes the node or sends a message that the network lacks.
pub(super) fn guard(translation: &Translation, cluster: &Cluster) -> String {
    format!(
        "negb (Node_eqb (node r) ({}X sx p)) ||\n     \
         negb (forallb (fun m => existsb (Message_eqb m) ({}X sx)) (out r))",
        translation.nodes, cluster.net
    )
}
