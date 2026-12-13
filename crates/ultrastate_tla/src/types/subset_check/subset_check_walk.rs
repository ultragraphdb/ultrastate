// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{
    Bound, Builtin, DefBody, DefId, ExceptKey, ExceptUpdate, Expr, ExprKind, Scope,
};
use tla_tools_value::Symbol;

use super::subset_check_mode::Mode;
use crate::utils::{bounded_seq, standard};
use crate::{Location, Refusal, SubsetError, TlaModule};

/// A walk over the definitions a module's roots reach, collecting refusals.
pub(super) struct Walk<'m> {
    module: &'m TlaModule,
    mode: Mode,
    done: HashSet<DefId>,
    stack: Vec<DefId>,
    refusals: Vec<SubsetError>,
}

impl<'m> Walk<'m> {
    pub(super) fn new(module: &'m TlaModule, mode: Mode) -> Self {
        Self {
            module,
            mode,
            done: HashSet::new(),
            stack: Vec::new(),
            refusals: Vec::new(),
        }
    }

    pub(super) fn into_refusals(self) -> Vec<SubsetError> {
        self.refusals
    }

    pub(super) fn refuse(&mut self, refusal: Refusal, location: Option<Location>) {
        self.refusals.push(SubsetError::new(refusal, location));
    }

    /// Walks the definitions `required`, refusing each one missing, and `optional`.
    pub(super) fn roots(&mut self, required: &[&str], optional: &[&str]) {
        for name in required {
            match self.module.definition(name) {
                Some(def) => self.definition(def),
                None => self.refuse(Refusal::MissingDefinition((*name).to_owned()), None),
            }
        }
        for def in optional
            .iter()
            .filter_map(|name| self.module.definition(name))
        {
            self.definition(def);
        }
    }

    /// Walks the definition `def`, once, refusing it if it reaches itself.
    fn definition(&mut self, def: DefId) {
        if self.stack.contains(&def) {
            let name = self.module.definition_name(def).to_owned();
            let location = self.module.definition_location(def);
            self.refuse(Refusal::Recursion(name), Some(location));
            return;
        }
        if self.module.is_standard(def) || !self.done.insert(def) {
            return;
        }
        let module = self.module;
        if module.definition_name(def) == bounded_seq::NAME
            && !bounded_seq::is_canonical(module, def)
        {
            self.refuse(
                Refusal::RedefinedBSeq,
                Some(module.definition_location(def)),
            );
        }
        self.stack.push(def);
        match &self.module.spec().def(def).body {
            DefBody::Expr(body) => self.expr(def, body),
            DefBody::Function { bounds, body } => {
                for bound in bounds {
                    self.expr(def, &bound.set);
                }
                self.expr(def, body);
            }
        }
        let _walked = self.stack.pop();
    }

    /// Walks `expr`, written in the body of `ctx`.
    fn expr(&mut self, ctx: DefId, expr: &Expr) {
        match &expr.kind {
            ExprKind::Bool(_)
            | ExprKind::Int(_)
            | ExprKind::Str(_)
            | ExprKind::Var(_)
            | ExprKind::Const(_)
            | ExprKind::Local(_) => {}
            ExprKind::Call { def, scope, args } => {
                self.scope(ctx, scope);
                self.call(ctx, expr, *def, args);
            }
            ExprKind::CallParam { args, .. } => {
                self.refused(ctx, expr, Refusal::OperatorParameter, args)
            }
            ExprKind::CallConst { id, args } => {
                let name = self.module.spec().constants[id.index()]
                    .name
                    .as_str()
                    .to_owned();
                self.refused(ctx, expr, Refusal::UnsupportedOperator(name), args);
            }
            ExprKind::Builtin { op, args } => self.builtin(ctx, expr, *op, args),
            ExprKind::OpArg(_) => self.at(ctx, expr, Refusal::OperatorParameter),
            ExprKind::And(items)
            | ExprKind::Or(items)
            | ExprKind::SetEnum(items)
            | ExprKind::Tuple(items)
            | ExprKind::Product(items) => self.all(ctx, items),
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => self.each(ctx, &[cond, then, otherwise]),
            ExprKind::Case { arms, other } => self.case(ctx, arms, other.as_deref()),
            ExprKind::Quant { bounds, body, .. }
            | ExprKind::SetMap { bounds, body }
            | ExprKind::Function { bounds, body } => self.bound(ctx, bounds, body),
            ExprKind::UnboundedQuant { body, .. } => {
                self.at(ctx, expr, Refusal::UnboundedQuantifier);
                self.expr(ctx, body);
            }
            ExprKind::Choose { set, body, .. } => self.choose(ctx, expr, set.as_deref(), body),
            ExprKind::SetFilter { bound, pred } => self.each(ctx, &[&bound.set, pred]),
            ExprKind::Record(fields) => fields.iter().for_each(|(_, value)| self.expr(ctx, value)),
            ExprKind::RecordSet(fields) => self.record_set(ctx, fields),
            ExprKind::FuncSet { domain, range } => self.each(ctx, &[domain, range]),
            ExprKind::FuncApp { func, args } => {
                self.expr(ctx, func);
                self.all(ctx, args);
            }
            ExprKind::Dot { record, .. } => self.expr(ctx, record),
            ExprKind::Except { base, updates } => self.except(ctx, base, updates),
            ExprKind::BoxAction { .. } => self.at(ctx, expr, temporal("[A]_v")),
            ExprKind::AngleAction { .. } => self.at(ctx, expr, temporal("<<A>>_v")),
            ExprKind::Fairness { .. } => self.at(ctx, expr, temporal("WF_v or SF_v")),
        }
    }

    fn each(&mut self, ctx: DefId, items: &[&Expr]) {
        for item in items {
            self.expr(ctx, item);
        }
    }

    /// Refuses `refusal` at `expr` and walks its arguments.
    fn refused(&mut self, ctx: DefId, expr: &Expr, refusal: Refusal, args: &[Expr]) {
        self.at(ctx, expr, refusal);
        self.all(ctx, args);
    }

    fn case(&mut self, ctx: DefId, arms: &[(Expr, Expr)], other: Option<&Expr>) {
        for (guard, value) in arms {
            self.expr(ctx, guard);
            self.expr(ctx, value);
        }
        if let Some(other) = other {
            self.expr(ctx, other);
        }
    }

    fn bound(&mut self, ctx: DefId, bounds: &[Bound], body: &Expr) {
        for bound in bounds {
            self.expr(ctx, &bound.set);
        }
        self.expr(ctx, body);
    }

    fn choose(&mut self, ctx: DefId, expr: &Expr, set: Option<&Expr>, body: &Expr) {
        match set {
            Some(set) => self.expr(ctx, set),
            None => self.at(ctx, expr, Refusal::UnboundedChoose),
        }
        self.expr(ctx, body);
    }

    fn except(&mut self, ctx: DefId, base: &Expr, updates: &[ExceptUpdate]) {
        self.expr(ctx, base);
        for update in updates {
            for key in &update.path {
                if let ExceptKey::Apply(args) = key {
                    self.all(ctx, args);
                }
            }
            self.expr(ctx, &update.value);
        }
    }

    fn all(&mut self, ctx: DefId, items: &[Expr]) {
        for item in items {
            self.expr(ctx, item);
        }
    }

    /// The arguments of the parameterized instances `scope` applies a definition through, as
    /// `k` in `I(k)!Op`.
    fn scope(&mut self, ctx: DefId, scope: &Scope) {
        if let Scope::Instance { parent, args } = scope {
            self.all(ctx, args);
            self.scope(ctx, parent);
        }
    }

    /// The call `expr` of `def`: a standard definition `TLA-core` refuses is refused, another
    /// definition walked, and the capacity of `BSeq(S, n)` refused unless it is a constant.
    fn call(&mut self, ctx: DefId, expr: &Expr, def: DefId, args: &[Expr]) {
        self.all(ctx, args);
        if let (true, [_, capacity]) = (bounded_seq::is_call(self.module, expr), args)
            && !bounded_seq::is_constant(self.module, capacity)
        {
            let written = self.module.written(ctx, capacity).unwrap_or("?").to_owned();
            self.at(ctx, capacity, Refusal::SeqCapacity(written));
        }
        if !self.module.is_standard(def) {
            self.definition(def);
            return;
        }
        if let Some(refusal) = standard::refusal(self.module.definition_name(def)) {
            self.at(ctx, expr, refusal);
        }
    }

    /// The fields of a record set, each refused by name if its domain is unbounded.
    fn record_set(&mut self, ctx: DefId, fields: &[(Symbol, Expr)]) {
        for (field, set) in fields {
            match self.unbounded_name(set) {
                Some(domain) => {
                    let refusal = Refusal::UnboundedField {
                        field: field.as_str().to_owned(),
                        domain,
                    };
                    self.at(ctx, set, refusal);
                    for arg in call_args(set) {
                        self.expr(ctx, arg);
                    }
                }
                None => self.expr(ctx, set),
            }
        }
    }

    /// The name of the unbounded domain `set` writes, if it is one.
    fn unbounded_name(&self, set: &Expr) -> Option<String> {
        if let ExprKind::Builtin {
            op: Builtin::String,
            ..
        } = &set.kind
        {
            return Some("STRING".to_owned());
        }
        let ExprKind::Call { def, .. } = &set.kind else {
            return None;
        };
        let name = self.module.definition_name(*def);
        (self.module.is_standard(*def) && standard::is_unbounded(name)).then(|| name.to_owned())
    }

    /// The operator `op` at `expr`.
    fn builtin(&mut self, ctx: DefId, expr: &Expr, op: Builtin, args: &[Expr]) {
        self.all(ctx, args);
        let refusal = match op {
            Builtin::Prime | Builtin::Unchanged => {
                (self.mode == Mode::Node).then_some(Refusal::Primed)
            }
            Builtin::Enabled => Some(Refusal::Enabled),
            Builtin::Always => Some(temporal("[]")),
            Builtin::Eventually => Some(temporal("<>")),
            Builtin::LeadsTo => Some(temporal("~>")),
            Builtin::PlusArrow => Some(temporal("-+->")),
            Builtin::Cdot => Some(temporal("\\cdot")),
            Builtin::String => Some(Refusal::UnboundedDomain("STRING".to_owned())),
            Builtin::Boolean
            | Builtin::And
            | Builtin::Or
            | Builtin::Eq
            | Builtin::Neq
            | Builtin::Not
            | Builtin::Implies
            | Builtin::Equiv
            | Builtin::In
            | Builtin::NotIn
            | Builtin::SubsetEq
            | Builtin::Cup
            | Builtin::Cap
            | Builtin::SetMinus
            | Builtin::Powerset
            | Builtin::Union
            | Builtin::Domain => None,
        };
        if let Some(refusal) = refusal {
            self.at(ctx, expr, refusal);
        }
    }

    /// Refuses `refusal` at `expr`, written in the body of `ctx`.
    fn at(&mut self, ctx: DefId, expr: &Expr, refusal: Refusal) {
        let location = self.module.expr_location(ctx, expr);
        self.refuse(refusal, Some(location));
    }
}

/// The refusal of the temporal operator `operator`.
fn temporal(operator: &str) -> Refusal {
    Refusal::Temporal(operator.to_owned())
}

/// The arguments of `set` if it is a call.
fn call_args(set: &Expr) -> &[Expr] {
    if let ExprKind::Call { args, .. } = &set.kind {
        args
    } else {
        &[]
    }
}
