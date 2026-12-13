// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod typer_parts;

use std::collections::HashMap;

use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, ExprKind};

use crate::{
    EnumType, FunctionType, IntDomain, Location, Refusal, Sentinel, SubsetError, TlaModel, TlaType,
};

/// Reads the `TLA-core` type of set expressions of a model, remembering each named definition's
/// type and every named integer domain it meets.
pub(crate) struct Typer<'m> {
    model: &'m TlaModel,
    types: HashMap<DefId, TlaType>,
    domains: Vec<IntDomain>,
}

impl<'m> Typer<'m> {
    pub(crate) fn new(model: &'m TlaModel) -> Self {
        Self {
            model,
            types: HashMap::new(),
            domains: Vec::new(),
        }
    }

    /// The named integer domains met so far, in the order they were met.
    pub(crate) fn into_domains(self) -> Vec<IntDomain> {
        self.domains
    }

    /// The type of the definition `name`, a set without parameters.
    pub(crate) fn named(&mut self, name: &str) -> Result<TlaType, SubsetError> {
        let Some(def) = self.model.module().definition(name) else {
            return Err(SubsetError::new(
                Refusal::MissingDefinition(name.to_owned()),
                None,
            ));
        };
        self.definition_type(def)
    }

    /// The type of the definition `def`, a set without parameters.
    fn definition_type(&mut self, def: DefId) -> Result<TlaType, SubsetError> {
        if let Some(ty) = self.types.get(&def) {
            return Ok(ty.clone());
        }
        let module = self.model.module();
        let name = module.definition_name(def).to_owned();
        let info = module.spec().def(def);
        let DefBody::Expr(body) = &info.body else {
            let refusal = Refusal::UnsupportedType(format!("the function definition {name}"));
            return Err(SubsetError::new(
                refusal,
                Some(module.definition_location(def)),
            ));
        };
        if !info.params.is_empty() {
            let refusal = Refusal::UnsupportedType(format!("{name}, which takes parameters"));
            return Err(SubsetError::new(
                refusal,
                Some(module.definition_location(def)),
            ));
        }
        let ty = self.set_type(def, body, Some(&name))?;
        if let TlaType::Int(domain) = &ty
            && !self
                .domains
                .iter()
                .any(|known| known.name() == Some(name.as_str()))
        {
            self.domains.push(domain.clone());
        }
        let _previous = self.types.insert(def, ty.clone());
        Ok(ty)
    }

    /// The type of the set `expr`, written in the body of `ctx`, named `name` if a definition
    /// names it.
    pub(crate) fn set_type(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        name: Option<&str>,
    ) -> Result<TlaType, SubsetError> {
        if let ExprKind::Call { def, args, .. } = &expr.kind
            && args.is_empty()
        {
            return self.call_type(ctx, expr, *def, name);
        }
        if let ExprKind::Builtin { op, args } = &expr.kind {
            if matches!(op, Builtin::Boolean) {
                return Ok(TlaType::Bool(vec![false, true]));
            }
            if matches!(op, Builtin::String) {
                return Err(self.refuse(ctx, expr, Refusal::UnboundedDomain("STRING".to_owned())));
            }
            if let (Builtin::Powerset, [element]) = (op, args.as_slice()) {
                return Ok(TlaType::Subset(Box::new(
                    self.set_type(ctx, element, None)?,
                )));
            }
            if matches!(op, Builtin::Cup) {
                return self.union_type(ctx, expr, name);
            }
        }
        if let ExprKind::RecordSet(fields) = &expr.kind {
            return self.record_set_type(ctx, expr, fields, name, None);
        }
        if let ExprKind::FuncSet { domain, range } = &expr.kind {
            let domain = self.set_type(ctx, domain, None)?;
            let range = self.set_type(ctx, range, None)?;
            return Ok(TlaType::Function(FunctionType::new(domain, range)));
        }
        if let ExprKind::Product(items) = &expr.kind {
            let items = items.iter().map(|item| self.set_type(ctx, item, None));
            return Ok(TlaType::Tuple(items.collect::<Result<_, _>>()?));
        }
        if let ExprKind::SetEnum(items) = &expr.kind {
            if let Some(strings) = string_items(items) {
                return Ok(TlaType::Enum(EnumType::new(name, strings)));
            }
            if let Some(booleans) = bool_items(items) {
                return Ok(TlaType::Bool(booleans));
            }
        }
        self.int_type(ctx, expr, name, None)
    }

    /// The type of the call `expr` of the definition `def` without arguments.
    fn call_type(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        def: DefId,
        name: Option<&str>,
    ) -> Result<TlaType, SubsetError> {
        let module = self.model.module();
        if !module.is_standard(def) {
            return self.definition_type(def);
        }
        let standard = module.definition_name(def);
        if matches!(standard, "Nat" | "Int" | "Real") {
            return Err(self.refuse(ctx, expr, Refusal::UnboundedDomain(standard.to_owned())));
        }
        self.int_type(ctx, expr, name, None)
    }

    /// The integers `expr` evaluates to, with the value of the definition `sentinel` as the
    /// domain's sentinel.
    fn int_type(
        &self,
        ctx: DefId,
        expr: &Expr,
        name: Option<&str>,
        sentinel: Option<DefId>,
    ) -> Result<TlaType, SubsetError> {
        let what = name.unwrap_or("a set");
        let refusal = |message: String| Refusal::UnsupportedType(format!("{what}: {message}"));
        let value = self
            .model
            .eval_in(ctx, expr)
            .map_err(|m| self.refuse(ctx, expr, refusal(m)))?;
        let elements = value
            .elements()
            .map_err(|e| self.refuse(ctx, expr, refusal(e.0)))?;
        let values: Option<Vec<i64>> = elements
            .iter()
            .map(|element| element.as_int().map(i64::from))
            .collect();
        let Some(values) = values else {
            let message = "neither integers, strings, records nor booleans".to_owned();
            return Err(self.refuse(ctx, expr, refusal(message)));
        };
        let sentinel = sentinel.and_then(|def| {
            let sentinel_value = self.model.eval_definition(def).ok()?.as_int()?;
            let name_of = self.model.module().definition_name(def);
            Some(Sentinel::new(name_of, i64::from(sentinel_value)))
        });
        Ok(TlaType::Int(IntDomain::new(name, values, sentinel)))
    }

    /// The refusal `refusal` at `expr`, written in the body of `ctx`.
    fn refuse(&self, ctx: DefId, expr: &Expr, refusal: Refusal) -> SubsetError {
        SubsetError::new(refusal, Some(self.at(ctx, expr)))
    }

    /// Where `expr`, written in the body of `ctx`, stands.
    fn at(&self, ctx: DefId, expr: &Expr) -> Location {
        let module = self.model.module();
        module.location(module.spec().def(ctx).module, expr.span.start)
    }
}

/// The strings of `items` if each is a string literal.
fn string_items(items: &[Expr]) -> Option<Vec<String>> {
    items
        .iter()
        .map(|item| {
            if let ExprKind::Str(text) = &item.kind {
                Some(text.as_str().to_owned())
            } else {
                None
            }
        })
        .collect()
}

/// The booleans of `items` if each is a boolean literal.
fn bool_items(items: &[Expr]) -> Option<Vec<bool>> {
    let mut booleans = items
        .iter()
        .map(|item| {
            if let ExprKind::Bool(value) = &item.kind {
                Some(*value)
            } else {
                None
            }
        })
        .collect::<Option<Vec<bool>>>()?;
    booleans.sort_unstable();
    booleans.dedup();
    Some(booleans)
}
