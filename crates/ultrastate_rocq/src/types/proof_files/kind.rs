// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::ir::UnionTy;
use crate::types::printer::{Printer, level};
use crate::types::schema::Constructor;
use crate::types::translation::Translation;

/// One kind of step: a local event, or the arrival of a message of one type.
#[derive(Clone, Debug)]
pub(super) struct Kind {
    /// The constructor of the local event or of the message.
    pub(super) name: String,
    /// The event's arguments but the node `p`.
    pub(super) args: Vec<String>,
    /// What holds of the arguments when the step is taken.
    pub(super) premise: String,
    pub(super) event: String,
    pub(super) is_arrival: bool,
}

/// The kinds of steps of the cluster: the local events, then the arrivals.
pub(super) fn all(translation: &Translation, printer: &Printer<'_>) -> Vec<Kind> {
    let schema = &translation.schema;
    let local = schema
        .of(UnionTy::Event)
        .filter(|event| translation.local_events.contains(&event.name))
        .map(|event| local(event, printer));
    let arrivals = schema
        .of(UnionTy::Message)
        .map(|message| arrival(message, translation));
    local.chain(arrivals).collect()
}

fn local(event: &Constructor, printer: &Printer<'_>) -> Kind {
    let args: Vec<String> = (1..=event.fields.len()).map(|n| format!("a{n}")).collect();
    let domains = event.fields.iter().zip(&args);
    let domains = domains
        .map(|((_, set), name)| printer.chosen(name, set))
        .filter(|domain| !domain.is_true())
        .map(|domain| domain.at(level::AND - 1).render(0, 0));
    let domains: Vec<String> = domains.collect();
    let premise = if domains.is_empty() {
        "True".to_owned()
    } else {
        domains.join(" /\\ ")
    };
    Kind {
        name: event.name.clone(),
        premise,
        event: used(&event.name, &args),
        args,
        is_arrival: false,
    }
}

fn arrival(message: &Constructor, translation: &Translation) -> Kind {
    let mut fields = message.fields.iter();
    let to = fields.position(|(name, _)| *name == translation.address);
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
    Kind {
        name: message.name.clone(),
        premise: format!("{} st ({})", translation.net, used(&message.name, &names)),
        event: used(event, &names),
        args: names.into_iter().filter(|name| name != "p").collect(),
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
