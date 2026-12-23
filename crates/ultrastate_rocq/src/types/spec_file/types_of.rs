// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::ir::{Term, Ty, UnionTy};
use crate::types::names::argument;
use crate::types::printer::{Printer, level};
use crate::types::schema::{Constructor, Enumeration, Record, Schema};
use crate::types::translation::{Cluster, Translation};

/// The constants, the enumerations, the records, the messages and the events.
pub(super) fn text(translation: &Translation, printer: &Printer<'_>) -> String {
    let schema = &translation.schema;
    let constants = schema
        .constants
        .iter()
        .map(|(name, ty)| (name.clone(), printer.ty(ty, false)));
    let mut out = format!(
        "Class Constants := mkConstants {}.\n",
        fields(constants.collect())
    );
    for (name, k) in &schema.members {
        let k = printer.program(k).at(level::ARGUMENT).render(0, 0);
        out.push_str(&format!("Abbreviation {name} := (Member {k}).\n"));
    }
    out.push('\n');
    for enumeration in &schema.enumerations {
        out.push_str(&enumerated(enumeration));
        out.push('\n');
    }
    for record in &schema.records {
        out.push_str(&recorded(record, printer));
        out.push('\n');
    }
    for union in [UnionTy::Message, UnionTy::Event] {
        out.push_str(&format!("Inductive {union:?} :=\n"));
        let lines: Vec<String> = schema
            .of(union)
            .map(|item| constructed(item, printer))
            .collect();
        out.push_str(&lines.join("\n"));
        out.push_str(".\n\n");
    }
    if let Some(cluster) = &translation.cluster {
        out.push_str(&arrivals(schema, cluster));
        out.push('\n');
    }
    out.push_str("Record NodeOut := mkOut { node : Node; out : list Message }.\n");
    out
}

/// `{ a : A; b : B }`, on more lines than one where it is long.
pub(crate) fn fields(items: Vec<(String, String)>) -> String {
    let items: Vec<String> = items
        .into_iter()
        .map(|(name, ty)| format!("{name} : {ty}"))
        .collect();
    let short = items.join("; ");
    if short.len() <= 80 {
        return format!("{{ {short} }}");
    }
    let mut lines = vec![String::new()];
    let last = items.len() - 1;
    for (at, item) in items.into_iter().enumerate() {
        let item = if at == last { item } else { format!("{item};") };
        let used = lines.last().map_or(0, String::len);
        if used > 0 && used + item.len() + 1 > 110 {
            lines.push(String::new());
        }
        if let Some(line) = lines.last_mut() {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(&item);
        }
    }
    format!("{{\n  {} }}", lines.join("\n  "))
}

fn enumerated(enumeration: &Enumeration) -> String {
    let name = &enumeration.name;
    let names: Vec<&str> = enumeration
        .elements
        .iter()
        .map(|(_, constructor)| constructor.as_str())
        .collect();
    let pairs: Vec<String> = names.iter().map(|one| format!("{one}, {one}")).collect();
    let other = if names.len() > 1 {
        " | _, _ => false"
    } else {
        ""
    };
    format!(
        "Inductive {name} := {}.\nDefinition {name}_eqb (a b : {name}) : bool :=\n  match a, b with {} => true{other} end.\n",
        names.join(" | "),
        pairs.join(" | "),
    )
}

fn recorded(record: &Record, printer: &Printer<'_>) -> String {
    let name = &record.name;
    let items = record
        .fields
        .iter()
        .map(|field| (field.projection.clone(), printer.ty(&field.ty, false)));
    let mut out = format!(
        "Record {name} := {} {}.\n",
        record.make,
        fields(items.collect())
    );
    if !printer.schema.has_function(&Ty::Record(name.clone())) {
        let equal = record.fields.iter().map(|field| {
            let of = |a: &str| Term::Field(field.projection.clone(), Box::new(Term::name(a)));
            Term::eq(field.ty.clone(), of("a"), of("b"))
        });
        let body = printer.right(&equal.collect::<Vec<_>>());
        out.push_str(&super::defined(
            &format!("{name}_eqb (a b : {name}) : bool"),
            body.at(level::OPEN),
        ));
    }
    out
}

fn constructed(item: &Constructor, printer: &Printer<'_>) -> String {
    let schema = printer.schema;
    let records = schema.records.iter().map(|record| record.name.as_str());
    let enumerations = schema.enumerations.iter().map(|known| known.name.as_str());
    let types: Vec<&str> = ["Z", "bool", "list", "prod"]
        .into_iter()
        .chain(records)
        .chain(enumerations)
        .collect();
    let mut line = format!("| {}", item.name);
    for (name, set) in &item.fields {
        line.push_str(&format!(
            " ({} : {})",
            argument(name, &types),
            printer.ty(&set.element(), false)
        ));
    }
    line
}

/// The event that a message arrives as, and the node a message is addressed to.
fn arrivals(schema: &Schema, cluster: &Cluster) -> String {
    let (mut events, mut addresses) = (Vec::new(), Vec::new());
    for message in schema.of(UnionTy::Message) {
        let names: Vec<String> = (1..=message.fields.len())
            .map(|n| format!(" a{n}"))
            .collect();
        let event = schema
            .of(UnionTy::Event)
            .find(|event| event.is_arrival && event.tag == message.tag);
        let event = event.map_or("", |event| event.name.as_str());
        events.push(format!(
            "  | {}{} => {event}{}\n",
            message.name,
            names.concat(),
            names.concat()
        ));
        let to = message
            .fields
            .iter()
            .position(|(name, _)| *name == cluster.address);
        let of = |at: usize| if Some(at) == to { " a" } else { " _" };
        let parts: String = (0..message.fields.len()).map(of).collect();
        addresses.push(format!("  | {}{parts} => a\n", message.name));
    }
    format!(
        "(* The event that a message arrives as, and the node it is addressed to. *)\n\
         Definition of_message (m : Message) : Event :=\n  match m with\n{}  end.\n\
         Definition to_of (m : Message) : Z :=\n  match m with\n{}  end.\n",
        events.concat(),
        addresses.concat(),
    )
}
