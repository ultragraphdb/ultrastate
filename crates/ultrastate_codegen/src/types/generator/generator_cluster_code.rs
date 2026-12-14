// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use ultrastate_tla::{ClusterShape, Location, TlaModel};

use super::generator_cluster::{Field, action_name, body, claim_type, field, local};
use crate::types::expr_scope::ExprScope;
use crate::utils::code::variant;
use crate::utils::names::{cite, snake};
use crate::utils::wrap::method_doc;
use crate::{GenError, Printer, RustType};

/// The derives of the state struct and the action type.
pub(super) const DERIVE: &str =
    "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]";

/// The methods of the state struct besides the claims' predicates.
const METHODS: [&str; 3] = ["init", "next", "actions"];

/// What the cluster's code is printed from: the state struct's name and fields, the locals of
/// `next`, the functions and constants it calls, and the printed values.
pub(super) struct ClusterCode {
    /// The state struct's name.
    pub name: String,
    /// The state variables.
    pub fields: Vec<Field>,
    /// The conjunct of `TypeOK` that types each state variable.
    pub typed_at: Vec<Location>,
    /// The locals of the action's node, event and step result.
    pub node: String,
    pub event: String,
    pub result: String,
    /// The local of the node `next` updates, and of a message sent.
    pub slot: String,
    pub message: String,
    /// The function of `Step`.
    pub step: String,
    /// The domain constant of the node identities, and their number.
    pub ids: String,
    pub count: usize,
    /// The constant of the local events, with its code when the crate lacks it.
    pub events: (String, Option<String>),
    /// The type of the step result's `out`.
    pub out: RustType,
    /// The variants of `Message`.
    pub message_tags: Vec<String>,
    /// The initial value of each field, in declaration order.
    pub init: Vec<String>,
    /// The new value of each history variable, by field.
    pub history: Vec<(String, String)>,
    /// The `impl` block of the claims' predicates; empty without one.
    pub claims: String,
}

impl ClusterCode {
    /// The code of the cluster `name` with `fields`, its locals named after the action's
    /// parameters and its `LET` definition.
    pub(super) fn new(
        name: &str,
        fields: &[Field],
        printer: &Printer<'_>,
        shape: &ClusterShape<'_>,
    ) -> Result<Self, GenError> {
        claim_type(printer, name, "the cluster's state")?;
        claim_type(printer, action_name(), "the cluster's action")?;
        let spec = printer.model().module().spec();
        let params = spec.param_names.get(&shape.action());
        let param = |i: usize, default: &str| {
            params
                .and_then(|p| p.get(i))
                .map_or(default.to_owned(), |n| n.as_str().to_owned())
        };
        let mut taken: Vec<String> = fields.iter().map(|(f, _, _)| f.clone()).collect();
        let mut take = |stem: &str| {
            let fresh = local(printer, stem, &taken);
            taken.push(fresh.clone());
            fresh
        };
        let node = take(&param(0, "p"));
        let event = take(&param(1, "e"));
        let result = take(spec.def(shape.result()).name.as_str());
        let slot = take("slot");
        let message = take("m");
        let out = printer
            .table()
            .struct_fields("NodeOut")?
            .iter()
            .find(|f| f.name() == "out")
            .map(|f| f.ty().clone())
            .ok_or_else(|| GenError::Internal("NodeOut without out".to_owned()))?;
        let message_tags = printer
            .table()
            .union_variants("Message")?
            .iter()
            .map(|v| v.tag().to_owned())
            .collect();
        Ok(Self {
            name: name.to_owned(),
            fields: fields.to_vec(),
            typed_at: Vec::new(),
            node,
            event,
            result,
            slot,
            message,
            step: String::new(),
            ids: String::new(),
            count: 0,
            events: (String::new(), None),
            out,
            message_tags,
            init: Vec::new(),
            history: Vec::new(),
            claims: String::new(),
        })
    }

    /// Every local of `next`: no local of a printed history value takes one.
    pub(super) fn locals(&self) -> Vec<String> {
        let mut locals: Vec<String> = self.fields.iter().map(|(f, _, _)| f.clone()).collect();
        locals.extend([self.slot.clone(), self.message.clone()]);
        locals
    }

    /// Prints each of the configuration's invariants that the printer translates as a
    /// predicate; returns the claims printed and those left to the checks, the properties
    /// among them.
    pub(super) fn print_claims(
        &mut self,
        printer: &mut Printer<'_>,
        model: &TlaModel,
        vars: &HashMap<usize, (String, RustType)>,
    ) -> Result<(Vec<String>, Vec<String>), GenError> {
        let module = model.module();
        let (mut printed, mut left, mut methods) = (Vec::new(), Vec::new(), Vec::new());
        for claim in model.invariants() {
            let found = module.definition(claim);
            let without_params =
                found.is_some_and(|d| module.spec().param_names.get(&d).is_none_or(Vec::is_empty));
            let expr = found
                .filter(|_| without_params)
                .and_then(|d| body(printer, d).map(|b| (d, b)));
            let Some((def, expr)) = expr else {
                left.push(claim.clone());
                continue;
            };
            let scope = ExprScope {
                params: Vec::new(),
                lets: Vec::new(),
                vars: vars.clone(),
                locals: Vec::new(),
            };
            match printer.print_scoped(def, expr, &scope, Some(&RustType::Bool)) {
                Ok((code, RustType::Bool)) => {
                    let method = snake(claim);
                    let taken = METHODS.contains(&method.as_str())
                        || self.fields.iter().any(|(f, _, _)| *f == method);
                    if taken {
                        return Err(GenError::unsupported(
                            format!("the claim {claim}, whose predicate {method} a method takes"),
                            None,
                        ));
                    }
                    methods.push(format!(
                        "    /// `{claim}` ({}).\n    #[must_use]\n    pub fn {method}(&self) -> bool {{\n        {code}\n    }}",
                        cite(&module.definition_location(def))
                    ));
                    printed.push(claim.clone());
                }
                Ok(_) | Err(GenError::Unsupported { .. } | GenError::Subset(_)) => {
                    left.push(claim.clone());
                }
                Err(error) => return Err(error),
            }
        }
        left.extend(model.properties().iter().cloned());
        if !methods.is_empty() {
            self.claims = format!("impl {} {{\n{}\n}}\n", self.name, methods.join("\n\n"));
        }
        Ok((printed, left))
    }

    /// The `impl` block of `actions` and the addressee of a message.
    pub(super) fn actions_code(&self, model: &TlaModel, shape: &ClusterShape<'_>) -> String {
        let module = model.module();
        let (events, _) = &self.events;
        let (p, e, m) = (&self.node, &self.event, &self.message);
        let address = snake(shape.address());
        let doc = method_doc(&format!(
            "The actions of `{next}` ({at}) in this state, in order: each node of `{ids}` with each \
             event of `{local}`, then each message of `{net}` delivered to its addressee, `{addr}`.",
            next = module.definition_name(shape.next()),
            at = cite(&module.definition_location(shape.next())),
            ids = module.definition_name(shape.node_ids()),
            local = module.definition_name(shape.local_events()),
            net = self.field_tla(shape.net().index()),
            addr = shape.address(),
        ));
        format!(
            "impl {name} {{\n{doc}    \
             pub fn actions(&self) -> impl Iterator<Item = {action}> + use<> {{\n        \
             let {net_local} = self.{net_field};\n        \
             {ids_const}.into_iter()\n            \
             .flat_map(|{p}| {events}.into_iter().map(move |{e}| {action}::new({p}, {e})))\n            \
             .chain({net_local}.iter().map(|{m}| {action}::new(Self::addressee({m}), Event::from({m}))))\n    }}\n\n    \
             /// The node `{m}` is addressed to: its field `{addr}`.\n    \
             fn addressee({m}: Message) -> i32 {{\n        match {m} {{\n            {arms} => i32::from({address}),\n        }}\n    }}\n}}\n",
            name = self.name,
            net_field = self.field_name(shape.net().index()),
            net_local = self.field_name(shape.net().index()),
            addr = shape.address(),
            action = action_name(),
            ids_const = self.ids,
            arms = self.address_arms(&address),
        )
    }

    /// The patterns of every message variant binding the addressee field `address`.
    fn address_arms(&self, address: &str) -> String {
        self.message_tags
            .iter()
            .map(|tag| variant("Message", tag, &format!("{address}, ..")))
            .collect::<Vec<_>>()
            .join("\n            | ")
    }

    /// The field of the variable `index`.
    pub(super) fn field_name(&self, index: usize) -> String {
        field(&self.fields, index).map_or_else(|_| String::new(), |(f, _, _)| f.clone())
    }

    /// The `TLA+` name of the variable `index`.
    pub(super) fn field_tla(&self, index: usize) -> String {
        field(&self.fields, index).map_or_else(|_| String::new(), |(_, _, t)| t.clone())
    }
}
