// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Bound, ExceptKey, ExceptUpdate, Expr, ExprKind};
use tla_tools_value::Symbol;

use super::{Analyzer, Frame, Src};

impl Analyzer<'_> {
    /// The source of `expr`'s value; records every read on the way.
    pub(super) fn value(&mut self, expr: &Expr, ctx: &mut Vec<Frame>) -> Src {
        match &expr.kind {
            ExprKind::Bool(_)
            | ExprKind::Int(_)
            | ExprKind::Str(_)
            | ExprKind::Const(_)
            | ExprKind::Var(_) => Src::Other,
            ExprKind::Local(local) => Self::lookup(ctx, local.hops, local.slot),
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
            ExprKind::OpArg(_) => self.opaque(),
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
                if let Some(set) = set {
                    self.read(set, ctx);
                }
                Self::bind(ctx, pattern);
                self.consume(std::slice::from_ref(&**body), ctx)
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
                Src::Other
            }
            ExprKind::FuncApp { func, args } => {
                self.read(func, ctx);
                self.consume(args, ctx)
            }
            ExprKind::Except { base, updates } => self.except(base, updates, ctx),
        }
    }

    /// `IF cond THEN then ELSE otherwise`: the condition read, the branches merged.
    fn choice(&mut self, cond: &Expr, then: &Expr, otherwise: &Expr, ctx: &mut Vec<Frame>) -> Src {
        self.read(cond, ctx);
        let then = self.value(then, ctx);
        let otherwise = self.value(otherwise, ctx);
        self.merge(then, otherwise)
    }

    /// An operator passed as an argument, which may read anything: `s` counts as read whole.
    fn opaque(&mut self) -> Src {
        self.reads.whole = true;
        Src::Other
    }

    /// Reads `args` whole; their value is none of `s`.
    fn consume(&mut self, args: &[Expr], ctx: &mut Vec<Frame>) -> Src {
        self.read_all(args, ctx);
        Src::Other
    }

    /// `record.field`: a read of the field when `record` is `s`.
    fn dot(&mut self, record: &Expr, field: Symbol, ctx: &mut Vec<Frame>) -> Src {
        match self.value(record, ctx) {
            Src::S => {
                let _new = self.reads.fields.insert(field.as_str().to_owned());
                Src::Field(field)
            }
            other @ (Src::Field(_) | Src::Other) => {
                self.used(other);
                Src::Other
            }
        }
    }

    /// A `CASE`: each guard read, the arms' values merged.
    fn case(&mut self, arms: &[(Expr, Expr)], other: Option<&Expr>, ctx: &mut Vec<Frame>) -> Src {
        let mut result: Option<Src> = None;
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
        result.unwrap_or(Src::Other)
    }

    /// A construct that binds `bounds` around `body`: the sets and the body read whole.
    fn bounds(&mut self, bounds: &[Bound], body: &Expr, ctx: &mut Vec<Frame>) -> Src {
        for bound in bounds {
            self.read(&bound.set, ctx);
            Self::bind(ctx, &bound.pattern);
        }
        self.read(body, ctx);
        Src::Other
    }

    /// A set of records: each field's set read whole.
    fn record_set(&mut self, fields: &[(Symbol, Expr)], ctx: &mut Vec<Frame>) -> Src {
        fields.iter().for_each(|(_, set)| self.read(set, ctx));
        Src::Other
    }

    /// A record: a field of `s` placed in it is read; `s` placed whole passes through.
    fn record(&mut self, fields: &[(Symbol, Expr)], ctx: &mut Vec<Frame>) -> Src {
        for (_, value) in fields {
            let src = self.value(value, ctx);
            if let Src::Field(_) = src {
                self.used(src);
            }
        }
        Src::Other
    }

    /// `[base EXCEPT ...]`: the record keeps the other fields of `base`, so its source is that of
    /// `base`. `@` stands for the old value; when `base` is `s`, using it reads the first field of
    /// its path.
    fn except(&mut self, base: &Expr, updates: &[ExceptUpdate], ctx: &mut Vec<Frame>) -> Src {
        let base = self.value(base, ctx);
        for update in updates {
            for key in &update.path {
                match key {
                    ExceptKey::Apply(args) => self.read_all(args, ctx),
                    ExceptKey::Field(_) => {}
                }
            }
            let at = match (base, update.path.first()) {
                (Src::S, Some(ExceptKey::Field(field))) => Src::Field(*field),
                (Src::S, Some(ExceptKey::Apply(_)) | None) => Src::S,
                (Src::Field(_) | Src::Other, _) => Src::Other,
            };
            if let Some(frame) = ctx.last_mut() {
                let _previous = frame.insert(update.at, at);
            }
            let src = self.value(&update.value, ctx);
            if let Src::Field(_) = src {
                self.used(src);
            }
        }
        base
    }
}
