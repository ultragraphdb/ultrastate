// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::types_of::fields;
use super::{conjunction, defined, fill};
use crate::types::doc::Doc;
use crate::types::ir::{Set, Term, Ty};
use crate::types::printer::{Piece, Printer, applied, level};
use crate::types::reader::Value;
use crate::types::translation::{Cluster, Translation, Variable};

/// The states, `Init`, the action and `Next` of the cluster `cluster`.
pub(super) fn text(translation: &Translation, cluster: &Cluster, printer: &Printer<'_>) -> String {
    let items = translation
        .variables
        .iter()
        .map(|variable| (variable.name.clone(), printer.ty(&variable.ty, false)));
    let mut out = format!(
        "(* The cluster *)\nRecord State := mkState {}.\n\n",
        fields(items.collect())
    );
    let initial = translation
        .variables
        .iter()
        .map(|variable| initial(variable, printer))
        .collect();
    out.push_str(&defined("Init (st : State) : Prop", conjunction(initial)));
    out.push('\n');
    let guard = "(~ NodeEq (node r) (NODES st p) \\/ ~ (forall m, In m (out r) -> NET st m))";
    out.push_str(&defined(
        "Take (p : Z) (e : Event) (st st' : State) : Prop",
        step(translation, cluster, printer, &[guard]),
    ));
    let is_node = printer
        .member(&Term::name("p"), &cluster.node_ids)
        .at(level::AND - 1)
        .render(0, 0);
    out.push_str(&fill(
        "\nDefinition Next (st st' : State) : Prop :=\n  exists p, IS_NODE /\\\n    \
         ((exists e, LocalEventOK e /\\ Take p e st st') \\/\n     \
         (exists m, NET st m /\\ to_of m = p /\\ Take p (of_message m) st st')).\n",
        &[("IS_NODE", &is_node), ("NET", &cluster.net)],
    ));
    out
}

/// `text` with the names of the variables of the nodes and of the network.
fn named(translation: &Translation, cluster: &Cluster, text: &str) -> String {
    fill(
        text,
        &[("NODES", &translation.nodes), ("NET", &cluster.net)],
    )
}

/// What a step of the node `p` by the event `e` makes of each variable, after `first`.
pub(crate) fn step(
    translation: &Translation,
    cluster: &Cluster,
    printer: &Printer<'_>,
    first: &[&str],
) -> Doc {
    let changed = [
        "(forall q, NODES st' q = upd (NODES st) p (node r) q)",
        "(forall m, NET st' m <-> NET st m \\/ In m (out r))",
    ];
    let parts = first.iter().chain(&changed);
    let mut parts: Vec<Doc> = parts
        .map(|part| Doc::text(&named(translation, cluster, part)))
        .collect();
    let history = translation.history();
    parts.extend(history.map(|variable| updated(variable, printer).at(level::AND - 1)));
    let mut rows = vec![Doc::text(&named(
        translation,
        cluster,
        "let r := Step (NODES st p) e in",
    ))];
    let last = parts.len() - 1;
    for (at, part) in parts.into_iter().enumerate() {
        rows.extend([Doc::Line, part]);
        if at < last {
            rows.push(Doc::text(" /\\"));
        }
    }
    Doc::Row(rows)
}

/// The variable of the state `state` at its indices.
fn at_indices(variable: &Variable, state: &str) -> Piece {
    let mut args = vec![Piece::atom(state)];
    args.extend(variable.indices.iter().map(|name| Piece::atom(name)));
    applied(Doc::text(&variable.name), args)
}

/// `forall` the indices of `variable`, each in its domain where `is_bounded`, and `x`: `body`.
fn over_indices(
    variable: &Variable,
    x: Option<&str>,
    body: Piece,
    is_bounded: bool,
    printer: &Printer<'_>,
) -> Piece {
    let mut names: Vec<&str> = Vec::new();
    let mut inner = Vec::new();
    for (name, domain) in variable.indices.iter().zip(&variable.domains) {
        names.push(name);
        if is_bounded {
            inner.push(
                printer
                    .member(&Term::name(name), domain)
                    .at(level::IMPLIES - 1),
            );
            inner.push(Doc::text(" ->"));
            inner.push(Doc::Break);
        }
    }
    names.extend(x);
    if names.is_empty() {
        return body;
    }
    inner.push(body.at(level::IMPLIES));
    let head = Doc::text(&format!("forall {},", names.join(" ")));
    Piece::new(
        level::OPEN,
        vec![head, Doc::indent(vec![Doc::Break, Doc::Row(inner)])],
    )
}

/// What `Init` says of `variable`.
pub(super) fn initial(variable: &Variable, printer: &Printer<'_>) -> Piece {
    let held = at_indices(variable, "st");
    match &variable.initial {
        Value::Term(term, _) => {
            let row = vec![
                held.doc,
                Doc::text(" ="),
                Doc::Break,
                printer.program(term).at(level::RELATION - 1),
            ];
            over_indices(
                variable,
                None,
                Piece::new(level::RELATION, row),
                true,
                printer,
            )
        }
        Value::Set(set) if set.is_empty() => {
            let x = element(variable);
            let row = vec![Doc::text("~ "), applied(held.doc, vec![Piece::atom(x)]).doc];
            over_indices(
                variable,
                Some(x),
                Piece::new(level::NOT, row),
                true,
                printer,
            )
        }
        Value::Set(set) => {
            over_indices(variable, Some("x"), same(held, set, printer), true, printer)
        }
    }
}

/// What the action says of `variable`.
fn updated(variable: &Variable, printer: &Printer<'_>) -> Piece {
    let held = at_indices(variable, "st'");
    match &variable.update {
        Some(Value::Set(set)) => over_indices(
            variable,
            Some("x"),
            same(held, set, printer),
            false,
            printer,
        ),
        Some(Value::Term(term, _)) => {
            let row = vec![
                held.doc,
                Doc::text(" ="),
                Doc::Break,
                printer.program(term).at(level::RELATION - 1),
            ];
            over_indices(
                variable,
                None,
                Piece::new(level::RELATION, row),
                false,
                printer,
            )
        }
        None => held,
    }
}

/// `held x <-> x \in set`.
fn same(held: Piece, set: &Set, printer: &Printer<'_>) -> Piece {
    let left = applied(held.doc, vec![Piece::atom("x")]).doc;
    let right = printer.member(&Term::name("x"), set).at(level::IFF - 1);
    Piece::new(
        level::IFF,
        vec![
            left,
            Doc::text(" <->"),
            Doc::indent(vec![Doc::Break, right]),
        ],
    )
}

/// The name for an element of the set that `variable` holds.
fn element(variable: &Variable) -> &'static str {
    if matches!(variable.held, Ty::SetOf(ref ty) if matches!(**ty, Ty::Union(_))) {
        "m"
    } else {
        "x"
    }
}
