// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::MachineShape;

use super::Variable;
use super::translation_read::{Behaviour, check_step, variable_name};
use super::translation_variables::read_types;
use crate::RocqError;
use crate::types::ir::{Set, Ty, UnionTy};
use crate::types::reader::{Frame, Reader};

/// Reads the single machine of the shape `shape`.
pub(super) fn machine(
    reader: &mut Reader<'_>,
    shape: &MachineShape<'_>,
) -> Result<Behaviour, RocqError> {
    reader.events = Some(shape.events());
    let node = reader.domain(reader.named("Node")?)?;
    let message = reader.domain(reader.named("Message")?)?;
    let events = reader.domain(shape.events())?;
    let (Set::Record(_), Set::Cases(UnionTy::Message, _), Set::Cases(UnionTy::Event, events)) =
        (&node, &message, &events)
    else {
        let what =
            "a Node that is no record set, or a Message or Event that is no union of record sets";
        return Err(reader.refuse_def(shape.next(), what));
    };
    let step = reader.module.definition("Step");
    let step = step.ok_or_else(|| reader.refuse_def(shape.next(), "a machine without Step"))?;
    check_step(reader, step, &node)?;
    read_types(reader)?;
    let name = variable_name(reader, shape.node());
    let ty = Ty::Record("Node".to_owned());
    if !reader.variables.iter().all(|(_, known)| *known == ty) {
        let what = "a TypeOK whose variable is no element of Node";
        return Err(reader.refuse_def(reader.named("TypeOK")?, what));
    }
    let _outer = reader.names.begin();
    let frame = Frame::new(shape.init(), 0, Vec::new(), None);
    let initial = reader.whole(|reader| reader.at(shape.initial(), &frame, &[], &ty))?;
    let state = Variable {
        name: name.clone(),
        ty: ty.clone(),
        indices: Vec::new(),
        domains: Vec::new(),
        held: ty,
        initial,
        update: None,
    };
    Ok(Behaviour {
        cluster: None,
        nodes: name,
        events: events.clone(),
        variables: vec![state],
    })
}
