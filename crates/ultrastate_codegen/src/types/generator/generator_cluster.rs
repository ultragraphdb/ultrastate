// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use tla_tools_resolve::{DefBody, DefId, Expr};
use ultrastate_tla::{ClusterShape, ClusterTypes, Location, SubsetCheck, TlaModel};

use super::Generator;
use super::generator_cluster_code::ClusterCode;
use super::generator_cluster_items::{action_item, state_code};
use super::generator_values::values_const;
use crate::types::expr_scope::ExprScope;
use crate::types::generated_cluster::ClusterParts;
use crate::utils::helpers::helpers;
use crate::utils::names::{is_keyword, pascal, snake, upper};
use crate::{GenError, GeneratedCluster, Printer, RustType, SetElement};

/// The name of the action type.
const ACTION: &str = "Action";

/// A state variable: its field's name and type, and its `TLA+` name.
pub(super) type Field = (String, RustType, String);

impl Generator<'_> {
    /// The cluster of the model's root specification, when it declares variables, with
    /// `step` the function of `Step`; the types from the `first_type`th on are its own.
    ///
    /// # Errors
    /// - [`GenError::Subset`] when the specification is not a `TLA-core` cluster;
    /// - [`GenError::Unsupported`] when a variable's type has no Rust form here, the nodes are
    ///   not a function from the node identities `0..n` to `Node`, the network is not a set of
    ///   `Message`, a message lacks the addressee field, or a name is taken twice.
    pub(super) fn cluster(
        &self,
        printer: &mut Printer<'_>,
        step: &str,
        first_type: usize,
    ) -> Result<Option<GeneratedCluster>, GenError> {
        let model = self.model;
        let module = model.module();
        if module.spec().variables.is_empty() {
            return Ok(None);
        }
        if let Some(refusal) = SubsetCheck::cluster(module).refusals().first() {
            return Err(GenError::Subset(refusal.clone()));
        }
        let shape = ClusterShape::read(module)?;
        let (fields, typed_at) = fields(printer, model)?;
        let (ids, count) = node_ids(printer, &shape, &fields)?;
        check_network(printer, &shape, &fields, count)?;
        let name = pascal(shape.module());
        let mut code = ClusterCode::new(&name, &fields, printer, &shape)?;
        code.typed_at = typed_at;
        code.step = step.to_owned();
        (code.ids, code.count) = (ids, count);
        code.events = local_events(printer, &shape)?;
        let vars: HashMap<usize, (String, RustType)> = fields
            .iter()
            .enumerate()
            .map(|(i, (field, ty, _))| (i, (format!("self.{field}"), ty.clone())))
            .collect();
        printer.table_mut().set_proved(true);
        code.init = init_values(printer, &shape, &fields)?;
        code.history = history_values(printer, &shape, &fields, &code, &vars)?;
        printer.table_mut().set_proved(false);
        let (claims, left) = code.print_claims(printer, model, &vars)?;
        if let (_, RustType::Subset(net, _), _) = field(&fields, shape.net().index())? {
            printer.table_mut().use_set_op(net, "with");
        }
        let table = printer.table();
        let field_vis = if self.multiple { "pub(crate) " } else { "" };
        let mut types = table.type_items(field_vis)?.split_off(first_type);
        for union in table.set_unions() {
            if let Some(item) = types.iter_mut().find(|t| t.name() == union) {
                item.add_impl("index", &table.index_impl(&union)?);
            }
        }
        types.push(action_item(model, &shape));
        let mut impls = vec![
            ("actions".to_owned(), code.actions_code(model, &shape)),
            ("next".to_owned(), code.next_code(model, &shape)?),
        ];
        if !code.claims.is_empty() {
            impls.push(("claims".to_owned(), code.claims.clone()));
        }
        Ok(Some(GeneratedCluster::new(ClusterParts {
            nodes: code.field_name(shape.nodes().index()),
            variables: fields,
            state: state_code(&code, model, &shape),
            events: code.events.1.clone().map(|c| (code.events.0.clone(), c)),
            name,
            source_module: shape.module().to_owned(),
            types,
            impls,
            claims,
            left,
        })))
    }
}

/// The state variables in declaration order, each with the Rust type of the type `TypeOK` gives
/// it, and the conjunct of `TypeOK` that types each.
fn fields(
    printer: &mut Printer<'_>,
    model: &TlaModel,
) -> Result<(Vec<Field>, Vec<Location>), GenError> {
    let typed = ClusterTypes::read(model)?;
    let (mut fields, mut typed_at) = (Vec::new(), Vec::new());
    for variable in typed.variables() {
        let at = variable.typed_at();
        let before = printer.table().defs().len();
        let ty = printer.table_mut().classify(model, variable.ty(), at)?;
        printer.table_mut().note_typed_by(before, variable.name());
        let mut field = snake(variable.name());
        while is_keyword(&field) || field == "self" {
            field.push_str("_value");
        }
        fields.push((field, ty, variable.name().to_owned()));
        typed_at.push(at.clone());
    }
    Ok((fields, typed_at))
}

/// The domain constant of the node identities and their number: `nodes` is a function from
/// `0..n` to `Node`.
fn node_ids(
    printer: &Printer<'_>,
    shape: &ClusterShape<'_>,
    fields: &[Field],
) -> Result<(String, usize), GenError> {
    let module = printer.model().module();
    let ids = module.definition_name(shape.node_ids());
    let (_, nodes, tla) = field(fields, shape.nodes().index())?;
    let node = RustType::record("Node");
    let refused = || {
        GenError::unsupported(
            format!("the nodes {tla}, which are not a function from {ids} to Node"),
            var_at(printer, shape.nodes().index()),
        )
    };
    let RustType::Array(count, entry) = nodes else {
        return Err(refused());
    };
    let table = printer.table();
    let constant = table.canonical(&upper(ids));
    let values = table.domains().get(&constant);
    let zero_based =
        values.is_some_and(|v| v.is_zero_based() && usize::try_from(v.count()) == Ok(*count));
    if **entry != node || !zero_based {
        return Err(refused());
    }
    Ok((constant, *count))
}

/// Refuses a network other than a set of `Message`, and a message without the addressee field
/// or whose addressee may lie outside the `count` node identities.
fn check_network(
    printer: &Printer<'_>,
    shape: &ClusterShape<'_>,
    fields: &[Field],
    count: usize,
) -> Result<(), GenError> {
    let table = printer.table();
    let (_, net, tla) = field(fields, shape.net().index())?;
    let refused = || {
        GenError::unsupported(
            format!("the network {tla}, which is not a set of Message"),
            var_at(printer, shape.net().index()),
        )
    };
    let RustType::Subset(set, _) = net else {
        return Err(refused());
    };
    if table.set_element(set)? != &SetElement::Union("Message".to_owned()) {
        return Err(refused());
    }
    let module = printer.model().module();
    let message_at = module
        .definition("Message")
        .map(|d| module.definition_location(d));
    let last = i64::try_from(count).unwrap_or(i64::MAX) - 1;
    for variant in table.union_variants("Message")? {
        let address = variant
            .fields()
            .iter()
            .find(|f| f.name() == shape.address());
        let within = address
            .and_then(|f| f.ty().range())
            .is_some_and(|r| r.lo() >= 0 && r.hi() <= last);
        if !within {
            return Err(GenError::unsupported(
                format!(
                    "the message {}, whose field {} is not a node identity",
                    variant.tag(),
                    shape.address()
                ),
                message_at,
            ));
        }
    }
    Ok(())
}

/// The constant listing the local events: `LOCAL_EVENT` for `LocalEvent`, or another constant
/// with its code.
fn local_events(
    printer: &Printer<'_>,
    shape: &ClusterShape<'_>,
) -> Result<(String, Option<String>), GenError> {
    let name = printer
        .model()
        .module()
        .definition_name(shape.local_events());
    if name == "LocalEvent" {
        return Ok(("LOCAL_EVENT".to_owned(), None));
    }
    let code = values_const(printer, name, "Event")?;
    Ok((upper(name), Some(code)))
}

/// The value `Init` gives each variable, printed for its field's type.
fn init_values(
    printer: &mut Printer<'_>,
    shape: &ClusterShape<'_>,
    fields: &[Field],
) -> Result<Vec<String>, GenError> {
    let mut values = Vec::new();
    for (var, expr) in shape.initial() {
        let (_, ty, _) = field(fields, var.index())?;
        let scope = ExprScope {
            params: Vec::new(),
            lets: Vec::new(),
            vars: HashMap::new(),
            locals: Vec::new(),
        };
        let (code, got) = printer.print_scoped(shape.init(), expr, &scope, Some(ty))?;
        values.push(ty.store(&checked(&code, &got, ty)?));
    }
    Ok(values)
}

/// The new value of each history variable, printed for its field's type, reading the old state
/// through `self` and the step's result through its local.
fn history_values(
    printer: &mut Printer<'_>,
    shape: &ClusterShape<'_>,
    fields: &[Field],
    code: &ClusterCode,
    vars: &HashMap<usize, (String, RustType)>,
) -> Result<Vec<(String, String)>, GenError> {
    let mut values = Vec::new();
    let id = RustType::Int(crate::IntRange::new(
        0,
        i64::try_from(code.count).unwrap_or(1) - 1,
    ));
    for (var, expr) in shape.history() {
        let (name, ty, _) = field(fields, var.index())?;
        let scope = ExprScope {
            params: vec![
                (code.node.clone(), id.clone()),
                (code.event.clone(), RustType::union("Event")),
            ],
            lets: vec![(
                shape.result(),
                code.result.clone(),
                RustType::record("NodeOut"),
            )],
            vars: vars.clone(),
            locals: code.locals(),
        };
        let (value, got) = printer.print_scoped(shape.action(), expr, &scope, Some(ty))?;
        values.push((name.clone(), ty.store(&checked(&value, &got, ty)?)));
    }
    Ok(values)
}

/// `code`, of type `got`, where a value of `want` is expected. What a set's elements, or the
/// fields of a message or record, may hold beyond `want` is left to the type invariant.
fn checked(code: &str, got: &RustType, want: &RustType) -> Result<String, GenError> {
    let merged = got.merge(want)?;
    if merged.without_domains() != want.without_domains() {
        return Err(GenError::unsupported(
            format!("a value of {got:?} where {want:?} is expected"),
            None,
        ));
    }
    Ok(code.to_owned())
}

/// Where the variable `index` is declared.
fn var_at(printer: &Printer<'_>, index: usize) -> Option<Location> {
    let module = printer.model().module();
    let declared = module.spec().variables.get(index)?;
    Some(module.location(declared.module, declared.span.start))
}

/// The field of the variable `index`.
pub(super) fn field(fields: &[Field], index: usize) -> Result<&Field, GenError> {
    fields
        .get(index)
        .ok_or_else(|| GenError::Internal(format!("no variable {index}")))
}

/// The body of the definition `def` without parameters, or `None` for a function definition.
pub(super) fn body<'m>(printer: &Printer<'m>, def: DefId) -> Option<&'m Expr> {
    let info = printer.model().module().spec().def(def);
    if let DefBody::Expr(body) = &info.body {
        return Some(body);
    }
    None
}

/// `stem`, with `_value` appended while it is a keyword, the name of a helper or function, or
/// one of `taken`.
pub(super) fn local(printer: &Printer<'_>, stem: &str, taken: &[String]) -> String {
    let mut name = snake(stem);
    let clashes = |n: &str| {
        is_keyword(n)
            || n == "self"
            || taken.iter().any(|t| t == n)
            || helpers(0).iter().any(|(h, _)| *h == n)
            || printer.functions().iter().any(|f| f.name() == n)
    };
    while clashes(&name) {
        name.push_str("_value");
    }
    name
}

/// Refuses `name` for `what` when a type of the crate takes it.
pub(super) fn claim_type(printer: &Printer<'_>, name: &str, what: &str) -> Result<(), GenError> {
    if printer.table().defs().iter().any(|d| d.name() == name) {
        return Err(GenError::unsupported(
            format!("{what}, whose name {name} a type already takes"),
            None,
        ));
    }
    Ok(())
}

/// The action type's name.
pub(super) fn action_name() -> &'static str {
    ACTION
}
