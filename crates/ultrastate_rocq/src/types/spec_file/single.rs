// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::types_of::fields;
use super::{conjunction, defined, fill, machine};
use crate::types::printer::Printer;
use crate::types::translation::Translation;

/// The states, `Init`, the action and `Next` of a single machine. A step that changes nothing is
/// one too, as `Next` has no guard.
pub(super) fn text(translation: &Translation, printer: &Printer<'_>) -> String {
    let variables = translation.variables.iter();
    let items = variables.map(|item| (item.name.clone(), printer.ty(&item.ty, false)));
    let state = fields(items.collect());
    let initial = translation.variables.iter();
    let initial = initial.map(|variable| machine::initial(variable, printer));
    let init = defined("Init (st : State) : Prop", conjunction(initial.collect()));
    fill(
        TEXT,
        &[
            ("FIELDS", &state),
            ("INIT\n", &init),
            ("STATE", &translation.nodes),
        ],
    )
}

const TEXT: &str = "\
(* The machine: its state, and a step by any event. *)
Record State := mkState FIELDS.

INIT

Definition Take (e : Event) (st st' : State) : Prop := STATE st' = node (Step (STATE st) e).

Definition Next (st st' : State) : Prop := exists e, EventOK e /\\ Take e st st'.
";
