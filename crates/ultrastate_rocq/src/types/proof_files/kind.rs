// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::ir::{Term, UnionTy};
use crate::types::printer::{Printer, level};
use crate::types::schema::Constructor;
use crate::types::translation::{Cluster, Translation};

/// One kind of step: a local event, the arrival of a message of one type, or an event of a single
/// machine.
#[derive(Clone, Debug)]
pub(super) struct Kind {
    /// The constructor of the event or of the message.
    pub(super) name: String,
    /// The arguments of the lemmas after the states, each after a space: the node `p`, if there
    /// is one, and the event's.
    pub(super) args: String,
    /// What holds of the arguments when the step is taken: that `p` is a node, if there is one,
    /// and the domains of the event's or that the message is in the network.
    pub(super) premises: Vec<String>,
    /// The step, up to its two states: `Moves p (Stop)`, or `Take (Stop)` of a machine.
    pub(super) step: String,
    pub(super) is_arrival: bool,
}

/// The kinds of steps: the local events, then the arrivals.
pub(super) fn all(translation: &Translation, printer: &Printer<'_>) -> Vec<Kind> {
    let schema = &translation.schema;
    let local = schema
        .of(UnionTy::Event)
        .filter(|event| translation.local_events.contains(&event.name));
    let Some(cluster) = &translation.cluster else {
        return local.map(|event| of_machine(event, printer)).collect();
    };
    let is_node = printer.member(&Term::name("p"), &cluster.node_ids);
    let is_node = is_node.doc.render(0, 0);
    let local = local.map(|event| local_event(event, &is_node, printer));
    let arrivals = schema
        .of(UnionTy::Message)
        .map(|message| arrival(message, translation, cluster, &is_node));
    local.chain(arrivals).collect()
}

/// The names of the arguments of `event`.
fn arguments(event: &Constructor) -> Vec<String> {
    (1..=event.fields.len()).map(|n| format!("a{n}")).collect()
}

/// The domains of the arguments `args` of `event`.
fn domains(event: &Constructor, args: &[String], printer: &Printer<'_>) -> String {
    let domains = event.fields.iter().zip(args);
    let domains = domains
        .map(|((_, set), name)| printer.chosen(name, set))
        .filter(|domain| !domain.is_true())
        .map(|domain| domain.at(level::AND - 1).render(0, 0));
    let domains: Vec<String> = domains.collect();
    if domains.is_empty() {
        "True".to_owned()
    } else {
        domains.join(" /\\ ")
    }
}

fn of_machine(event: &Constructor, printer: &Printer<'_>) -> Kind {
    let args = arguments(event);
    Kind {
        name: event.name.clone(),
        premises: vec![domains(event, &args, printer)],
        step: format!("Take ({})", used(&event.name, &args)),
        args: used("", &args),
        is_arrival: false,
    }
}

fn local_event(event: &Constructor, is_node: &str, printer: &Printer<'_>) -> Kind {
    let args = arguments(event);
    Kind {
        name: event.name.clone(),
        premises: vec![is_node.to_owned(), domains(event, &args, printer)],
        step: format!("Moves p ({})", used(&event.name, &args)),
        args: used(" p", &args),
        is_arrival: false,
    }
}

fn arrival(
    message: &Constructor,
    translation: &Translation,
    cluster: &Cluster,
    is_node: &str,
) -> Kind {
    let mut fields = message.fields.iter();
    let to = fields.position(|(name, _)| *name == cluster.address);
    let names = (0..message.fields.len()).map(|at| {
        if Some(at) == to {
            "p".to_owned()
        } else {
            format!("a{}", at + 1)
        }
    });
    let names: Vec<String> = names.collect();
    let mut events = translation.schema.of(UnionTy::Event);
    let event = events.find(|event| event.is_arrival && event.tag == message.tag);
    let event = event.map_or("", |event| event.name.as_str());
    let sent = format!("{} st ({})", cluster.net, used(&message.name, &names));
    let args: Vec<String> = names.iter().filter(|name| *name != "p").cloned().collect();
    Kind {
        name: message.name.clone(),
        premises: vec![is_node.to_owned(), sent],
        step: format!("Moves p ({})", used(event, &names)),
        args: used(" p", &args),
        is_arrival: true,
    }
}

/// `constructor` on `args`.
fn used(constructor: &str, args: &[String]) -> String {
    let mut text = constructor.to_owned();
    for arg in args {
        text.push(' ');
        text.push_str(arg);
    }
    text
}
