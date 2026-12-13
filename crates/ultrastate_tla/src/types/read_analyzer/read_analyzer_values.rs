// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Bound, Expr, ExprKind, Pattern};
use tla_tools_value::Symbol;

use super::{Frame, MAX_VISITS, ReadAnalyzer};
use crate::types::read_source::ReadSource;

impl ReadAnalyzer<'_> {
    /// The source of `expr`'s value; records every read on the way.
    pub(super) fn value(&mut self, expr: &Expr, ctx: &mut Vec<Frame>) -> ReadSource {
        self.visits += 1;
        if self.visits > MAX_VISITS {
            return self.whole();
        }
        match &expr.kind {
            ExprKind::Bool(_)
            | ExprKind::Int(_)
            | ExprKind::Str(_)
            | ExprKind::Const(_)
            | ExprKind::Var(_) => ReadSource::Other,
            ExprKind::Local(local) => self.lookup(ctx, local.hops, local.slot),
            ExprKind::Dot { record, field } => self.dot(record, *field, ctx),
            ExprKind::Call { def, scope, args } => self.call(*def, scope, args, ctx),
            ExprKind::Builtin { args, .. }
            | ExprKind::CallParam { args, .. }
            | ExprKind::CallConst { args, .. }
            | ExprKind::And(args)
            | ExprKind::Or(args)
            | ExprKind::SetEnum(args)
            | ExprKind::Tuple(args)
            | ExprKind::Product(args) => self.consume(args, ctx),
            ExprKind::OpArg(_) => self.whole(),
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => self.choice(cond, then, otherwise, ctx),
            ExprKind::Case { arms, other } => self.case(arms, other.as_deref(), ctx),
            ExprKind::Quant { bounds, body, .. }
            | ExprKind::SetMap { bounds, body }
            | ExprKind::Function { bounds, body } => self.bounds(bounds, body, ctx),
            ExprKind::UnboundedQuant { slots, body, .. } => {
                Self::bind_slots(ctx, slots);
                self.consume(std::slice::from_ref(&**body), ctx)
            }
            ExprKind::Choose { pattern, set, body } => {
                self.choose(pattern, set.as_deref(), body, ctx)
            }
            ExprKind::SetFilter { bound, pred } => {
                self.bounds(std::slice::from_ref(&**bound), pred, ctx)
            }
            ExprKind::Record(fields) => self.record(fields, ctx),
            ExprKind::RecordSet(fields) => self.record_set(fields, ctx),
            ExprKind::FuncSet {
                domain: first,
                range: second,
            }
            | ExprKind::BoxAction {
                action: first,
                sub: second,
            }
            | ExprKind::AngleAction {
                action: first,
                sub: second,
            }
            | ExprKind::Fairness {
                sub: first,
                action: second,
                ..
            } => {
                self.read(first, ctx);
                self.read(second, ctx);
                ReadSource::Other
            }
            ExprKind::FuncApp { func, args } => {
                self.read(func, ctx);
                self.consume(args, ctx)
            }
            ExprKind::Except { base, updates } => self.except(base, updates, ctx),
        }
    }

    /// `IF cond THEN then ELSE otherwise`: the condition read, the branches merged.
    fn choice(
        &mut self,
        cond: &Expr,
        then: &Expr,
        otherwise: &Expr,
        ctx: &mut Vec<Frame>,
    ) -> ReadSource {
        self.read(cond, ctx);
        let then = self.value(then, ctx);
        let otherwise = self.value(otherwise, ctx);
        self.merge(then, otherwise)
    }

    /// `CHOOSE pattern \in set : body`: the set and the body read whole.
    fn choose(
        &mut self,
        pattern: &Pattern,
        set: Option<&Expr>,
        body: &Expr,
        ctx: &mut Vec<Frame>,
    ) -> ReadSource {
        if let Some(set) = set {
            self.read(set, ctx);
        }
        Self::bind(ctx, pattern);
        self.consume(std::slice::from_ref(body), ctx)
    }

    /// Reads `args` whole; their value carries nothing more of `s`.
    fn consume(&mut self, args: &[Expr], ctx: &mut Vec<Frame>) -> ReadSource {
        self.read_all(args, ctx);
        ReadSource::Other
    }

    /// `record.field`: a read of the field when `record` is `s`; a read of `record` whole
    /// otherwise.
    fn dot(&mut self, record: &Expr, field: Symbol, ctx: &mut Vec<Frame>) -> ReadSource {
        match self.value(record, ctx) {
            ReadSource::Node => {
                let _new = self.reads.fields.insert(field.as_str().to_owned());
                ReadSource::Field(field)
            }
            other @ (ReadSource::Field(_) | ReadSource::Holds | ReadSource::Other) => {
                self.used(other);
                ReadSource::Other
            }
        }
    }

    /// A `CASE`: each guard read, the arms' values merged.
    fn case(
        &mut self,
        arms: &[(Expr, Expr)],
        other: Option<&Expr>,
        ctx: &mut Vec<Frame>,
    ) -> ReadSource {
        let mut result: Option<ReadSource> = None;
        let values = arms.iter().map(|(guard, value)| (Some(guard), value));
        for (guard, value) in values.chain(other.map(|other| (None, other))) {
            if let Some(guard) = guard {
                self.read(guard, ctx);
            }
            let src = self.value(value, ctx);
            result = Some(match result {
                None => src,
                Some(before) => self.merge(before, src),
            });
        }
        result.unwrap_or(ReadSource::Other)
    }

    /// A construct that binds `bounds` around `body`: the sets and the body read whole.
    pub(super) fn bounds(
        &mut self,
        bounds: &[Bound],
        body: &Expr,
        ctx: &mut Vec<Frame>,
    ) -> ReadSource {
        for bound in bounds {
            self.read(&bound.set, ctx);
            Self::bind(ctx, &bound.pattern);
        }
        self.read(body, ctx);
        ReadSource::Other
    }

    /// A set of records: each field's set read whole.
    fn record_set(&mut self, fields: &[(Symbol, Expr)], ctx: &mut Vec<Frame>) -> ReadSource {
        fields.iter().for_each(|(_, set)| self.read(set, ctx));
        ReadSource::Other
    }

    /// A record: a field of `s` placed in it is read; `s`, or a record holding it, placed in it
    /// makes the record hold `s`.
    fn record(&mut self, fields: &[(Symbol, Expr)], ctx: &mut Vec<Frame>) -> ReadSource {
        let mut holds = false;
        for (_, value) in fields {
            match self.value(value, ctx) {
                ReadSource::Node | ReadSource::Holds => holds = true,
                src @ ReadSource::Field(_) => self.used(src),
                ReadSource::Other => {}
            }
        }
        if holds {
            ReadSource::Holds
        } else {
            ReadSource::Other
        }
    }
}
