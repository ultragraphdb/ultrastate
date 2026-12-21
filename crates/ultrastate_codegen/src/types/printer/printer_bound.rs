// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, Expr, ExprKind, Pattern, Scope};
use ultrastate_tla::IntSet;

use super::{Printed, Printer};
use crate::types::bound_iter::BoundIter;
use crate::types::domain_source::DomainSource;
use crate::types::env::Env;
use crate::types::type_table::MOST_LISTED;
use crate::utils::closed::is_closed;
use crate::utils::code::{bare, paren, uses};
use crate::utils::names::{snake, upper};
use crate::{GenError, IntRange, RustType, SetDomain};

impl Printer<'_> {
    /// The integers of the closed set `expr`, written in the definition `ctx`: an interval over
    /// constants from its bounds, any other as `tla-rs` evaluates it.
    fn int_values(&mut self, ctx: DefId, expr: &Expr) -> Result<IntSet, GenError> {
        if let Some(values) = self.interval(expr) {
            return Ok(values);
        }
        let value = if let ExprKind::Call { def, args, .. } = &expr.kind
            && args.is_empty()
        {
            self.model.eval_definition(*def)
        } else {
            self.model.eval_in(ctx, expr)
        };
        let what = || format!("the set at {}", self.at(ctx, expr));
        let value = value.map_err(|message| GenError::Evaluation {
            what: what(),
            message,
        })?;
        let values = IntSet::of_value(&value).map_err(|message| GenError::Evaluation {
            what: what(),
            message,
        })?;
        values.ok_or_else(|| self.refuse(ctx, expr, "a bound over other than integers"))
    }

    /// The integers of the set `expr` when it, or the definition without parameters it calls, is
    /// written `a..b` over constants.
    fn interval(&self, expr: &Expr) -> Option<IntSet> {
        if let ExprKind::Call { def, args, .. } = &expr.kind
            && args.is_empty()
        {
            return self.model.interval_named(*def);
        }
        self.model.interval(expr)
    }

    /// The domain constant of the integer set `expr`, registered: named after the definition
    /// without parameters `expr` calls, or a fresh name for any other closed set.
    pub(crate) fn domain(&mut self, ctx: DefId, expr: &Expr) -> Result<String, GenError> {
        if let ExprKind::Call {
            def,
            scope: Scope::Global,
            args,
        } = &expr.kind
            && args.is_empty()
            && self.is_user(*def)
        {
            let owner = self.model.module().definition_name(*def).to_owned();
            let name = upper(&owner);
            let known = self.table.domain_source(&name);
            if known.is_some_and(|s| s.owner.as_deref() == Some(owner.as_str())) {
                return Ok(name);
            }
            let values = self.int_values(ctx, expr)?;
            let at = self.model.module().definition_location(*def);
            let source = DomainSource {
                owner: Some(owner),
                at,
            };
            self.table.register_domain(&name, source, values)?;
            return Ok(name);
        }
        if !is_closed(expr) {
            return Err(self.refuse(
                ctx,
                expr,
                "a set that reads a parameter, a bound variable or a LET definition, whose \
                 values the generator cannot list",
            ));
        }
        let values = self.int_values(ctx, expr)?;
        let at = self.at(ctx, expr);
        let name = self.table.anonymous_domain();
        let source = DomainSource { owner: None, at };
        self.table.register_domain(&name, source, values)?;
        Ok(name)
    }

    /// The least range that holds the values of the domain constant `name`; `0..=0` when it has
    /// none.
    fn domain_range(&self, name: &str) -> IntRange {
        let values = self.table.domains().get(name);
        match values.and_then(|v| v.first().zip(v.last())) {
            Some((lo, hi)) => IntRange::new(lo, hi),
            None => IntRange::point(0),
        }
    }

    /// A fresh local named after the variable the bound `x \in set` introduces.
    pub(crate) fn bound_name(
        &mut self,
        ctx: DefId,
        env: &Env,
        set: &Expr,
    ) -> Result<String, GenError> {
        let mut names = self.bound_names(ctx, env, set, 1)?;
        names
            .pop()
            .ok_or_else(|| GenError::Internal("a bound without a name".to_owned()))
    }

    /// A fresh local named after each of the `count` variables the bound `x, y \in set`
    /// introduces, in order.
    pub(crate) fn bound_names(
        &mut self,
        ctx: DefId,
        env: &Env,
        set: &Expr,
        count: usize,
    ) -> Result<Vec<String>, GenError> {
        let source = self
            .spec()
            .modules
            .get(env.module.index())
            .map(|module| module.source.clone())
            .unwrap_or_default();
        let start = usize::try_from(set.span.start).unwrap_or(usize::MAX);
        let before = source.get(..start).unwrap_or_default();
        // The span of a set in parentheses starts inside them.
        let before = before.trim_end_matches(|c: char| c == '(' || c.is_whitespace());
        let Some(mut before) = before.strip_suffix("\\in") else {
            return Err(self.refuse(ctx, set, "a bound other than x \\in S"));
        };
        let mut stems = Vec::new();
        for k in 0..count {
            if k > 0 {
                let Some(rest) = before.trim_end().strip_suffix(',') else {
                    return Err(self.refuse(ctx, set, "a bound other than x, y \\in S"));
                };
                before = rest;
            }
            before = before.trim_end();
            let len = before
                .chars()
                .rev()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .map(char::len_utf8)
                .sum::<usize>();
            let split = before.len().saturating_sub(len);
            stems.push(snake(before.get(split..).unwrap_or_default()));
            before = before.get(..split).unwrap_or_default();
        }
        Ok(stems.iter().rev().map(|stem| self.fresh(stem)).collect())
    }

    /// An iterator over the integer set `set`: a definition without parameters by its domain
    /// constant, or by a Rust range when the constant is one; a range `a..b` by a Rust range; and
    /// a bitset by its elements.
    pub(crate) fn iter_of(
        &mut self,
        ctx: DefId,
        set: &Expr,
        env: &mut Env,
    ) -> Result<BoundIter, GenError> {
        if let ExprKind::Call { def, scope, args } = &set.kind {
            if args.is_empty() && self.is_user(*def) && matches!(scope, Scope::Global) {
                let dom = self.domain(ctx, set)?;
                let values = self.table.domains().get(&dom).cloned().unwrap_or_default();
                let code = match self.table.wide_span(&dom) {
                    Some((lo, hi)) => format!("({lo}..={hi})"),
                    None => format!("{dom}.iter().copied()"),
                };
                return Ok(BoundIter {
                    code,
                    range: self.domain_range(&dom),
                    values: SetDomain::of(values.iter()),
                    constant: Some(dom),
                });
            }
            if self.model.module().definition_name(*def) == ".." {
                let (a, ar) = self.int_operand_of(ctx, set, args, 0, env)?;
                let (b, br) = self.int_operand_of(ctx, set, args, 1, env)?;
                let code = format!("({}..={})", paren(&a), paren(&b));
                let range = IntRange::new(ar.lo(), br.hi());
                return Ok(BoundIter {
                    code,
                    range,
                    values: SetDomain::of_range(range),
                    constant: None,
                });
            }
        }
        let (s, ty) = self.ex(ctx, set, env, None)?;
        let RustType::Bits(domain) = &ty else {
            return Err(self.refuse(ctx, set, "a bound over other than integers or a bitset"));
        };
        Ok(BoundIter {
            code: format!("bits({})", bare(&s)),
            range: domain.hull(),
            values: Some(*domain),
            constant: None,
        })
    }

    /// The `index`th argument of the range `a..b` as an integer.
    fn int_operand_of(
        &mut self,
        ctx: DefId,
        set: &Expr,
        args: &[Expr],
        index: usize,
        env: &mut Env,
    ) -> Result<(String, IntRange), GenError> {
        let (code, ty) = self.ex(ctx, self.arg(ctx, set, args, index)?, env, None)?;
        let range = ty
            .range()
            .ok_or_else(|| self.refuse(ctx, set, "a range a..b of other than integers"))?;
        Ok((code, range))
    }

    /// The slots of the names `x, y` a bound introduces.
    pub(crate) fn slots(
        &self,
        ctx: DefId,
        expr: &Expr,
        pattern: &Pattern,
    ) -> Result<Vec<usize>, GenError> {
        match pattern {
            Pattern::Names(slots) if !slots.is_empty() => Ok(slots.clone()),
            Pattern::Names(_) => Err(self.refuse(ctx, expr, "a bound of other than one name")),
            Pattern::Tuple(_) => Err(self.refuse(ctx, expr, "a bound of a tuple <<x, y>>")),
        }
    }

    /// The local slot a bound introduces: one name, not a tuple.
    pub(crate) fn one_slot(
        &self,
        ctx: DefId,
        expr: &Expr,
        pattern: &Pattern,
    ) -> Result<usize, GenError> {
        match pattern {
            Pattern::Names(slots) => match slots.as_slice() {
                [slot] => Ok(*slot),
                [] | [_, _, ..] => Err(self.refuse(ctx, expr, "a bound of other than one name")),
            },
            Pattern::Tuple(_) => Err(self.refuse(ctx, expr, "a bound of a tuple <<x, y>>")),
        }
    }

    /// `{x \in S : P(x)}` as the bitset of the elements of `S` that satisfy `P`, which may take
    /// the values the elements of `S` do.
    pub(crate) fn set_filter(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let ExprKind::SetFilter { bound, pred } = &expr.kind else {
            return Err(GenError::Internal("a set filter expected".to_owned()));
        };
        let slot = self.one_slot(ctx, expr, &bound.pattern)?;
        let found = self.iter_of(ctx, &bound.set, env)?;
        let (it, range) = (found.code, found.range);
        let hull = self.table.note_set(range, &self.at(ctx, expr))?;
        let name = self.bound_name(ctx, env, &bound.set)?;
        env.bind(slot, name.clone(), RustType::Int(range));
        let (p, _) = self.ex(ctx, pred, env, None)?;
        self.release(&name);
        let (acc, x) = (self.fresh("acc"), self.fresh("x"));
        self.release(&acc);
        self.release(&x);
        let code = format!(
            "{it}.filter(|&{name}| {}).fold(0, |{acc}, {x}| {acc} | bit({x}))",
            bare(&p)
        );
        Ok((code, RustType::Bits(found.values.unwrap_or(hull))))
    }

    /// `[x \in S |-> e]` as `S.map(...)`, an array over the domain `S`, which is `0..len`; with
    /// sizes, which list no domain, as the array of the values at each position.
    pub(crate) fn function(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let ExprKind::Function { bounds, body } = &expr.kind else {
            return Err(GenError::Internal("a function expected".to_owned()));
        };
        let [bound] = bounds.as_slice() else {
            return Err(self.refuse(ctx, expr, "a function of more than one argument"));
        };
        let slot = self.one_slot(ctx, expr, &bound.pattern)?;
        let dom = self.domain(ctx, &bound.set)?;
        let values = self.table.domains().get(&dom).cloned().unwrap_or_default();
        if !values.is_zero_based() {
            return Err(self.refuse(ctx, expr, "a function over other than 0..n"));
        }
        let is_listed = self.table.wide_span(&dom).is_none();
        let most = u128::try_from(MOST_LISTED).unwrap_or(u128::MAX);
        if !is_listed && (values.count() > most || !self.table.is_resized()) {
            return Err(self.refuse(ctx, expr, "a function over more than 65536 values"));
        }
        let name = self.bound_name(ctx, env, &bound.set)?;
        env.bind(slot, name.clone(), RustType::Int(self.domain_range(&dom)));
        let entry = if let Some(RustType::Array(_, entry)) = want {
            Some(&**entry)
        } else {
            None
        };
        let (b, t) = self.ex(ctx, body, env, entry)?;
        self.release(&name);
        let stored = t.store(&b);
        let call = stored
            .strip_suffix(&format!("({name})"))
            .filter(|f| is_path(f));
        let code = if !is_listed && !uses(&b, &name) {
            format!("core::array::from_fn(|_| {stored})")
        } else if !is_listed {
            format!(
                "core::array::from_fn(|{name}| {{\n    let {name} = \
                 i32::try_from({name}).unwrap_or(i32::MAX);\n    {stored}\n}})"
            )
        } else if let Some(f) = call {
            format!("{dom}.map({f})")
        } else if uses(&b, &name) {
            format!("{dom}.map(|{name}| {stored})")
        } else {
            format!("{dom}.map(|_| {stored})")
        };
        let len = usize::try_from(values.count())
            .map_err(|_| GenError::Internal("a function over a wide domain".to_owned()))?;
        Ok((code, RustType::Array(len, Box::new(t))))
    }
}

/// Whether `code` is a path such as `init_node` or `Node::new`, which `map` takes in place of a
/// closure that calls it.
fn is_path(code: &str) -> bool {
    !code.is_empty()
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':')
}
