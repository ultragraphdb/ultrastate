// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod generator_cluster;
mod generator_cluster_code;
mod generator_cluster_items;
mod generator_items;
mod generator_values;

use ultrastate_tla::{SubsetCheck, TlaModel, TlaModule};

use crate::utils::modules::module_file;
use crate::{CrateSubject, GenError, GeneratedCrate, Printer, RustType, TypeTable};

/// The generator: the crate of a `TLA-core` node specification's model. It prints `Step(s, e)`
/// as `step` and `InitNode(p)` as `init_node`, with every operator they call, the node's types,
/// the model's constants, the local events and the index of `Message`. When the model's root
/// specification is a `TLA-core` cluster, the crate holds the cluster too: its state, `init`,
/// its actions, `next`, and the invariants the printer translates.
pub struct Generator<'m> {
    model: &'m TlaModel,
    multiple: bool,
}

impl<'m> Generator<'m> {
    /// The generator of `model`'s crate, laid out one module per type and arm if `multiple`.
    #[must_use]
    pub fn new(model: &'m TlaModel, multiple: bool) -> Self {
        Self { model, multiple }
    }

    /// The crate's items. The module that defines `Step` must pass the subset check of a node
    /// specification first, and a root specification that declares variables that of a
    /// cluster.
    ///
    /// # Errors
    /// - [`GenError::Load`] when the module that defines `Step` cannot be read on its own;
    /// - [`GenError::Subset`] when a root specification that declares variables is not a
    ///   `TLA-core` cluster;
    /// - [`GenError::Subset`] for the first construct the subset check refuses in that module;
    /// - [`GenError::Subset`] or [`GenError::Unsupported`] when a type or construct has no Rust
    ///   form here, or `InitNode` is not a `Node`;
    /// - [`GenError::Range`] when an integer may leave `i32`, or the domains need more than
    ///   `i32` to store;
    /// - [`GenError::Evaluation`] when `tla-rs` cannot evaluate a domain or a set of values.
    pub fn generate(&self) -> Result<GeneratedCrate, GenError> {
        let model = self.model;
        let module = model.module();
        let step = module
            .definition("Step")
            .ok_or_else(|| GenError::unsupported("the missing definition Step", None))?;
        let source = module.definition_location(step).module().to_owned();
        let source_file = module_file(module.root(), &source).ok_or_else(|| {
            GenError::unsupported(
                format!("the module {source}, whose file is neither beside the root module nor in its lib/"),
                None,
            )
        })?;
        let check = SubsetCheck::node(&TlaModule::read(&source_file)?);
        if let Some(refusal) = check.refusals().first() {
            return Err(GenError::Subset(refusal.clone()));
        }
        let table = TypeTable::read(model)?;
        // The index refuses a `Message` of too many values before anything is printed.
        let index = table.index_impl("Message")?;
        let mut printer = Printer::new(model, table)?;
        let node = RustType::record("Node");
        let (step_fn, _) =
            printer.print_definition("Step", &[node.clone(), RustType::union("Event")])?;
        let storage = RustType::Int(printer.table().int_range());
        let (_, init) = printer.print_definition("InitNode", &[storage])?;
        if init != node {
            return Err(GenError::unsupported(
                "InitNode, whose value is not a Node",
                None,
            ));
        }
        let local_events = module
            .definition("LocalEvent")
            .map(|_| generator_values::values_const(&printer, "LocalEvent", "Event"))
            .transpose()?;
        let messages = generator_values::count(&printer, "Message")?;
        if !index.contains(&format!("pub const COUNT: usize = {messages};")) {
            return Err(GenError::Internal(
                "the index does not count every Message".to_owned(),
            ));
        }
        let first_type = printer.table().defs().len();
        let cluster = self.cluster(&mut printer, &step_fn, first_type)?;
        let mut items = generator_items::items(
            &printer,
            (local_events, &index),
            self.multiple,
            (first_type, cluster.as_ref()),
        )?;
        items.cluster = cluster;
        Ok(GeneratedCrate::new(
            CrateSubject::of(&source),
            (&source, &source_file),
            items,
            self.multiple,
        ))
    }
}
