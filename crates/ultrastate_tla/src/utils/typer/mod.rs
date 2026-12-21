// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod typer_parts;
mod typer_sentinels;
mod typer_seq;
mod typer_values;

use std::collections::HashMap;

use tla_tools_eval::{ConstBinding, Frames, Value};
use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, ExprKind};

use crate::utils::{bounded_seq, standard};
use crate::{
    EnumType, FunctionType, IntDomain, Location, Refusal, Sentinel, SubsetError, TlaModel, TlaType,
};
use typer_values::{Elements, renamed};

/// Reads the `TLA-core` type of set expressions of a model, remembering each named definition's
/// type and every named integer domain it meets.
pub(crate) struct Typer<'m> {
    model: &'m TlaModel,
    types: HashMap<DefId, TlaType>,
    domains: Vec<IntDomain>,
    /// The frames of each nested definition met, as the call that reached it builds them.
    frames: HashMap<DefId, Frames>,
    /// The definitions being typed, the innermost last.
    typing: Vec<DefId>,
}

impl<'m> Typer<'m> {
    pub(crate) fn new(model: &'m TlaModel) -> Self {
        Self {
            model,
            types: HashMap::new(),
            domains: Vec::new(),
            frames: HashMap::new(),
            typing: Vec::new(),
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

    /// The type of the definition `name`, a set without parameters, as its body in the
    /// specification writes it: a configuration that replaces `name` is not followed, one that
    /// replaces a definition the body reaches is. The type is not remembered.
    pub(crate) fn written(&mut self, name: &str) -> Result<TlaType, SubsetError> {
        let Some(def) = self.model.module().definition(name) else {
            return Err(SubsetError::new(
                Refusal::MissingDefinition(name.to_owned()),
                None,
            ));
        };
        self.guarded(def, |typer| typer.body_type(def, name))
    }

    /// The type of the definition `def`, a set without parameters, refused if typing it
    /// reaches it again.
    fn definition_type(&mut self, def: DefId) -> Result<TlaType, SubsetError> {
        if let Some(ty) = self.types.get(&def) {
            return Ok(ty.clone());
        }
        let name = self.model.module().definition_name(def).to_owned();
        let ty = self.guarded(def, |typer| typer.typed_definition(def, &name))?;
        if let TlaType::Int(domain) = &ty
            && !self
                .domains
                .iter()
                .any(|known| known.name() == domain.name())
        {
            self.domains.push(domain.clone());
        }
        let _previous = self.types.insert(def, ty.clone());
        Ok(ty)
    }

    /// Runs `type_it` with `def` among the definitions being typed, refusing `def` if it already
    /// is one.
    fn guarded(
        &mut self,
        def: DefId,
        type_it: impl FnOnce(&mut Self) -> Result<TlaType, SubsetError>,
    ) -> Result<TlaType, SubsetError> {
        if self.typing.contains(&def) {
            let module = self.model.module();
            let refusal = Refusal::Recursion(module.definition_name(def).to_owned());
            return Err(SubsetError::new(
                refusal,
                Some(module.definition_location(def)),
            ));
        }
        self.typing.push(def);
        let ty = type_it(self);
        let _typed = self.typing.pop();
        ty
    }

    /// The type of the definition `def`, or of the definition or value the configuration
    /// replaces it with, named `name`.
    fn typed_definition(&mut self, def: DefId, name: &str) -> Result<TlaType, SubsetError> {
        match self.model.override_of(def) {
            Some(ConstBinding::Def(target)) => {
                let target = *target;
                return self.guarded(target, |typer| typer.typed_definition(target, name));
            }
            Some(ConstBinding::Value(_) | ConstBinding::Table(_)) => {
                return self.value_type(def, name);
            }
            None => {}
        }
        self.body_type(def, name)
    }

    /// The type of the body of the definition `def`, named `name`, a set without parameters.
    fn body_type(&mut self, def: DefId, name: &str) -> Result<TlaType, SubsetError> {
        let module = self.model.module();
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
        self.set_type(def, body, Some(name))
    }

    /// The type of the set `expr`, written in the body of `ctx`, named `name` if a definition
    /// names it.
    pub(crate) fn set_type(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        name: Option<&str>,
    ) -> Result<TlaType, SubsetError> {
        if bounded_seq::is_call(self.model.module(), expr) {
            return self.seq_type(ctx, expr);
        }
        if let Some(refusal) = self.standard_refusal(expr) {
            return Err(self.refuse(ctx, expr, refusal));
        }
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
            if let Some(strings) = typer_values::string_items(items) {
                return Ok(TlaType::Enum(EnumType::new(name, strings)));
            }
            if let Some(booleans) = typer_values::bool_items(items) {
                return Ok(TlaType::Bool(booleans));
            }
        }
        self.int_type(ctx, expr, name, None)
    }

    /// The type of the call `expr` of the definition `def` without arguments, named `name` if a
    /// definition names it.
    fn call_type(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        def: DefId,
        name: Option<&str>,
    ) -> Result<TlaType, SubsetError> {
        let module = self.model.module();
        if !module.is_standard(def) {
            let ty = self.called_type(ctx, expr, def)?;
            return Ok(match name {
                Some(name) => renamed(ty, name),
                None => ty,
            });
        }
        self.int_type(ctx, expr, name, None)
    }

    /// The refusal of `expr` if it applies a standard definition `TLA-core` refuses, as
    /// `Seq(S)`.
    fn standard_refusal(&self, expr: &Expr) -> Option<Refusal> {
        let module = self.model.module();
        let ExprKind::Call { def, .. } = &expr.kind else {
            return None;
        };
        if !module.is_standard(*def) {
            return None;
        }
        standard::refusal(module.definition_name(*def))
    }

    /// The type of the definition `def`, which the call `expr`, written in the body of `ctx`,
    /// applies without arguments.
    pub(super) fn called_type(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        def: DefId,
    ) -> Result<TlaType, SubsetError> {
        if self.model.module().spec().def(def).depth > 0 && !self.frames.contains_key(&def) {
            let frames = self
                .frames_of(ctx)
                .and_then(|caller| self.model.call_frames(&caller, ctx, expr, def));
            let frames = frames.map_err(|message| {
                let what = self.model.module().definition_name(def);
                let refusal = Refusal::UnsupportedType(format!("{what}: {message}"));
                self.refuse(ctx, expr, refusal)
            })?;
            let _previous = self.frames.insert(def, frames);
        }
        self.definition_type(def)
    }

    /// The integers of the set `expr`, with the sentinel `sentinel`: an interval over constants
    /// from its bounds, any other as `tla-rs` evaluates it.
    fn int_type(
        &self,
        ctx: DefId,
        expr: &Expr,
        name: Option<&str>,
        sentinel: Option<Sentinel>,
    ) -> Result<TlaType, SubsetError> {
        if let Some(values) = self.model.interval(expr) {
            return Ok(TlaType::Int(IntDomain::new(name, values, sentinel)));
        }
        let what = name.unwrap_or("a set");
        let refusal = |message: String| Refusal::UnsupportedType(format!("{what}: {message}"));
        let value = self
            .eval(ctx, expr)
            .map_err(|m| self.refuse(ctx, expr, refusal(m)))?;
        let elements = Elements::of(&value).map_err(|m| self.refuse(ctx, expr, refusal(m)))?;
        match elements {
            Elements::Ints(values) => Ok(TlaType::Int(IntDomain::new(name, values, sentinel))),
            other @ (Elements::Strings(_)
            | Elements::Bools(_)
            | Elements::Records
            | Elements::Other) => Err(self.refuse(ctx, expr, refusal(other.refusal().to_owned()))),
        }
    }

    /// The type of the value the configuration gives the definition `def`, named `name`.
    fn value_type(&self, def: DefId, name: &str) -> Result<TlaType, SubsetError> {
        let module = self.model.module();
        let refuse = |message: String| {
            let refusal = Refusal::UnsupportedType(format!("{name}: {message}"));
            SubsetError::new(refusal, Some(module.definition_location(def)))
        };
        let value = self.model.eval_definition(def).map_err(refuse)?;
        match Elements::of(&value).map_err(refuse)? {
            Elements::Ints(values) => Ok(TlaType::Int(IntDomain::new(Some(name), values, None))),
            Elements::Strings(strings) => Ok(TlaType::Enum(EnumType::new(Some(name), strings))),
            Elements::Bools(booleans) => Ok(TlaType::Bool(booleans)),
            other @ (Elements::Records | Elements::Other) => {
                Err(refuse(other.refusal().to_owned()))
            }
        }
    }

    /// The frames of `ctx`: those its call built for a nested definition, a frame of its own for
    /// a module-level one.
    fn frames_of(&self, ctx: DefId) -> Result<Frames, String> {
        match self.frames.get(&ctx) {
            Some(frames) => Ok(frames.clone()),
            None => self.model.module_frames(ctx),
        }
    }

    /// The value of `expr`, written in the body of `ctx`.
    fn eval(&self, ctx: DefId, expr: &Expr) -> Result<Value, String> {
        self.model.eval_with(&self.frames_of(ctx)?, ctx, expr)
    }

    /// The refusal `refusal` at `expr`, written in the body of `ctx`.
    fn refuse(&self, ctx: DefId, expr: &Expr, refusal: Refusal) -> SubsetError {
        SubsetError::new(refusal, Some(self.at(ctx, expr)))
    }

    /// Where `expr`, written in the body of `ctx`, stands.
    fn at(&self, ctx: DefId, expr: &Expr) -> Location {
        self.model.module().expr_location(ctx, expr)
    }
}
