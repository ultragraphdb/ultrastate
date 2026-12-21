// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod generator_cluster;
mod generator_cluster_code;
mod generator_cluster_items;
mod generator_items;
mod generator_values;
mod generator_widen;

use ultrastate_tla::{SubsetCheck, TlaModel, TlaModule};

use self::generator_widen::widened;
use crate::types::generated_crate::CrateItems;
use crate::types::in_place::{InPlace, OUT};
use crate::types::type_table::MOST_LISTED;
use crate::utils::modules::module_file;
use crate::{
    CrateSubject, GenError, GeneratedCluster, GeneratedCrate, IntStorage, Printer, RustType,
    TypeField, TypeKind, TypeTable,
};

/// The generator: the crate of a `TLA-core` node specification's model. It prints `Step(s, e)`
/// as `step` and `InitNode(p)`, or a single machine's `InitNode`, as `init_node`, with every operator they call, the node's types,
/// the model's constants, the local events and the index of `Message`. When the model's root
/// specification is a `TLA-core` cluster, the crate holds the cluster too: its state, `init`,
/// its actions, `next`, and the invariants the printer translates.
pub struct Generator<'m> {
    model: &'m TlaModel,
    multiple: bool,
    storage: IntStorage,
    in_place: bool,
}

impl<'m> Generator<'m> {
    /// The generator of `model`'s crate, laid out one module per type and arm if `multiple`.
    #[must_use]
    pub fn new(model: &'m TlaModel, multiple: bool) -> Self {
        Self {
            model,
            multiple,
            storage: IntStorage::Signed,
            in_place: false,
        }
    }

    /// This generator, whose crate holds integers as `storage` says.
    #[must_use]
    pub fn with_storage(self, storage: IntStorage) -> Self {
        Self { storage, ..self }
    }

    /// This generator, whose crate also steps in place if `in_place`: `step_in_place` changes the
    /// node where it lies.
    #[must_use]
    pub fn with_in_place(self, in_place: bool) -> Self {
        Self { in_place, ..self }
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
    /// - [`GenError::Range`] when an integer may leave the type expressions compute in, or the
    ///   crate's storage does not hold a domain;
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
        let table = TypeTable::read_as(model, self.storage)?;
        let mut omitted = Vec::new();
        let index = self.message_index(&table, &mut omitted)?;
        let mut printer = Printer::new(model, table)?;
        let node = RustType::record("Node");
        let (step_fn, _) =
            printer.print_definition("Step", &[node.clone(), RustType::union("Event")])?;
        let storage = RustType::Int(printer.table().int_range());
        let ids: &[RustType] = if self.is_parameterless("InitNode") {
            &[]
        } else {
            &[storage]
        };
        let (_, init) = printer.print_definition("InitNode", ids)?;
        if init != node {
            return Err(GenError::unsupported(
                "InitNode, whose value is not a Node",
                None,
            ));
        }
        let local_events = self.local_events(&printer, &mut omitted)?;
        if let Some(index) = &index {
            let messages = generator_values::count(&printer, "Message")?;
            if !index.contains(&format!("pub const COUNT: usize = {messages};")) {
                return Err(GenError::Internal(
                    "the index does not count every Message".to_owned(),
                ));
            }
        }
        let first_type = printer.table().defs().len();
        let cluster = self.cluster(&mut printer, &step_fn, first_type)?;
        let mut items = generator_items::items(
            &printer,
            (local_events, index.as_deref()),
            self.multiple,
            (first_type, cluster.as_ref()),
        )?;
        items.cluster = cluster;
        items.omitted = omitted;
        if self.in_place {
            add_in_place(printer.table(), &mut items)?;
        }
        if self.storage == IntStorage::Unsigned {
            check_stored(printer.table())?;
            items = widened(items)?;
        }
        Ok(GeneratedCrate::new(
            CrateSubject::of(&source),
            (&source, &source_file),
            items,
            self.multiple,
        ))
    }

    /// The index of `Message`; `None` for a model without a cluster, none of whose types is a set
    /// of messages, when an index cannot number `Message`, and `omitted` says so. Elsewhere such
    /// a `Message` is refused, before anything is printed.
    fn message_index(
        &self,
        table: &TypeTable,
        omitted: &mut Vec<String>,
    ) -> Result<Option<String>, GenError> {
        let in_sets =
            self.has_variables() || table.set_unions().iter().any(|union| union == "Message");
        if !in_sets && let Some(reason) = table.unindexed_reason("Message")? {
            omitted.push(format!(
                "It leaves out the index of `Message` (`COUNT`, `index` and `from_index`). The \
                 generator prints none for {reason}."
            ));
            return Ok(None);
        }
        table.index_impl("Message").map(Some)
    }

    /// The constant that lists the values of `LocalEvent`, if the model defines it. `None` for a
    /// model without a cluster when a size changes them or they are more than a constant lists, and
    /// `omitted` says so.
    fn local_events(
        &self,
        printer: &Printer<'_>,
        omitted: &mut Vec<String>,
    ) -> Result<Option<String>, GenError> {
        if self.model.module().definition("LocalEvent").is_none() {
            return Ok(None);
        }
        if !self.has_variables()
            && let Some(read) = self.model.resized_read("LocalEvent")
        {
            omitted.push(format!(
                "It leaves out the list of the values of `LocalEvent`, which a size changes: {read}."
            ));
            return Ok(None);
        }
        let most = u128::try_from(MOST_LISTED).unwrap_or(u128::MAX);
        // A type `tla-rs` can evaluate but not read is listed as it stands.
        let is_listed = self.has_variables()
            || (self.model.type_of("LocalEvent"))
                .map_or(true, |ty| ty.cardinality().is_some_and(|n| n <= most));
        if !is_listed {
            omitted.push(format!(
                "It leaves out the list of the values of `LocalEvent`, which are more than \
                 {MOST_LISTED}."
            ));
            return Ok(None);
        }
        generator_values::values_const(printer, "LocalEvent", "Event").map(Some)
    }

    /// Whether the model defines `name` without parameters.
    fn is_parameterless(&self, name: &str) -> bool {
        let module = self.model.module();
        (module.definition(name)).is_some_and(|def| module.spec().def(def).params.is_empty())
    }

    /// Whether the model's root specification declares variables, as a cluster does.
    fn has_variables(&self) -> bool {
        !self.model.module().spec().variables.is_empty()
    }
}

/// Adds `step_in_place`, the functions it calls and the type `Out` it gives to `items`, whose types
/// are those of `table`.
///
/// # Errors
/// [`GenError::Unsupported`] when `Step` gives another record than of `node` and `out`, or the
/// specification gives a name that `--in_place` does.
fn add_in_place(table: &TypeTable, items: &mut CrateItems) -> Result<(), GenError> {
    let refuse = |what: String| Err(GenError::unsupported(what, None));
    let name = "NodeOut";
    let fields = table.struct_fields(name).unwrap_or_default();
    let field = |wanted: &str| fields.iter().find(|field| field.name() == wanted);
    let (Some(_), Some(out), 2) = (field("node"), field("out"), fields.len()) else {
        return refuse(
            "a Step that gives another record than [node, out], with --in_place".to_owned(),
        );
    };
    let cluster_types = items.cluster.iter().flat_map(GeneratedCluster::types);
    if (items.types.iter().chain(cluster_types)).any(|item| item.name() == OUT) {
        return refuse(format!(
            "a type {OUT}, the name --in_place gives the output"
        ));
    }
    let code = format!(
        "/// What `step_in_place` gives: the field `out` of a `{name}`.\npub type {OUT} = {};\n",
        out.ty().storage_type()?
    );
    items.aliases.push((OUT.to_owned(), code));
    let derived = InPlace::derive(&items.fns, name, items.small_node)?;
    items.fns.extend(derived);
    Ok(())
}

/// Refuses a struct field that may hold a negative integer, which an unsigned `Int` does not store.
/// The table refuses a negative domain; this finds a field whose type the printed code fixes.
fn check_stored(table: &TypeTable) -> Result<(), GenError> {
    for def in table.defs() {
        let TypeKind::Struct(fields) = def.kind() else {
            continue;
        };
        if let Some(field) = fields.iter().find(|field| holds_negative(field.ty())) {
            return Err(negative_field(def.name(), field));
        }
    }
    Ok(())
}

/// Whether a value of `ty` may hold a negative integer in itself, an array or an `Option`.
fn holds_negative(ty: &RustType) -> bool {
    match ty {
        RustType::Array(_, element) | RustType::Opt(element) => holds_negative(element),
        RustType::Int(range) => range.lo() < 0,
        RustType::Bool
        | RustType::Enum(_)
        | RustType::Bits(_)
        | RustType::Struct(..)
        | RustType::Union(..)
        | RustType::Seq(..)
        | RustType::Subset(..)
        | RustType::Unknown => false,
    }
}

/// The refusal of the field `field` of the struct `name`.
fn negative_field(name: &str, field: &TypeField) -> GenError {
    GenError::Range {
        what: format!(
            "the field {} of {name}, which may hold a negative value: --unsigned stores none",
            field.name()
        ),
        location: Some(field.location().clone()),
    }
}
