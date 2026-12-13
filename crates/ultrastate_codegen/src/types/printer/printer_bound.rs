// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Bound, DefId, Expr, ExprKind, Pattern};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, paren, uses};
use crate::utils::names::{snake, upper};
use crate::utils::tidy::regex;
use crate::{GenError, IntRange, RustType};

/// The values a bitset's elements may take when its domain is not known.
const ANY_BIT: IntRange = IntRange::new(0, 63);

impl Printer<'_> {
    /// The integers of the set `expr`, written in the definition `ctx`.
    pub(crate) fn int_values(&mut self, ctx: DefId, expr: &Expr) -> Result<Vec<i64>, GenError> {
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
        let elements = value.elements().map_err(|error| GenError::Evaluation {
            what: what(),
            message: error.0,
        })?;
        let values: Option<Vec<i64>> = elements.iter().map(|v| v.as_int().map(i64::from)).collect();
        let values =
            values.ok_or_else(|| self.refuse(ctx, expr, "a bound over other than integers"))?;
        self.table.note(&values);
        Ok(values)
    }

    /// The domain constant of the integer set `expr`, named after a definition if it is one.
    pub(crate) fn domain(&mut self, ctx: DefId, expr: &Expr) -> Result<String, GenError> {
        let name = if let ExprKind::Call { def, args, .. } = &expr.kind
            && args.is_empty()
        {
            upper(self.model.module().definition_name(*def))
        } else {
            self.table.anonymous_domain()
        };
        if !self.table.domains().contains_key(&name) {
            let values = self.int_values(ctx, expr)?;
            self.table.register_domain(&name, values);
        }
        Ok(name)
    }

    /// The values of the domain constant `name`.
    fn domain_range(&self, name: &str) -> IntRange {
        let values = self.table.domains().get(name);
        match (
            values.and_then(|v| v.first()),
            values.and_then(|v| v.last()),
        ) {
            (Some(lo), Some(hi)) => IntRange::new(*lo, *hi),
            _ => ANY_BIT,
        }
    }

    /// A fresh local named after the variable the bound `x \in set` introduces.
    pub(crate) fn bound_name(
        &mut self,
        ctx: DefId,
        env: &Env,
        set: &Expr,
    ) -> Result<String, GenError> {
        let source = self
            .spec()
            .modules
            .get(env.module.index())
            .map(|module| module.source.clone())
            .unwrap_or_default();
        let start = usize::try_from(set.span.start).unwrap_or(usize::MAX);
        let before = source.get(..start).unwrap_or_default().trim_end();
        let Some(before) = before.strip_suffix("\\in") else {
            return Err(self.refuse(ctx, set, "a bound other than x \\in S"));
        };
        let name: String = before
            .trim_end()
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let stem = snake(&name.chars().rev().collect::<String>());
        Ok(self.fresh(&stem))
    }

    /// An iterator over the integer set `set`, as Rust, with the values it yields.
    pub(crate) fn iter_of(
        &mut self,
        ctx: DefId,
        set: &Expr,
        env: &mut Env,
    ) -> Result<(String, IntRange), GenError> {
        if let ExprKind::Call { def, args, .. } = &set.kind {
            if args.is_empty() && self.is_user(*def) {
                let dom = self.domain(ctx, set)?;
                return Ok((format!("{dom}.iter().copied()"), self.domain_range(&dom)));
            }
            if self.model.module().definition_name(*def) == ".." {
                let (a, ar) = self.int_operand_of(ctx, set, args, 0, env)?;
                let (b, br) = self.int_operand_of(ctx, set, args, 1, env)?;
                let code = format!("({}..={})", paren(&a), paren(&b));
                return Ok((code, IntRange::new(ar.lo(), br.hi())));
            }
        }
        let (s, ty) = self.ex(ctx, set, env, None)?;
        let RustType::Bits(domain) = &ty else {
            return Err(self.refuse(ctx, set, "a bound over other than integers or a bitset"));
        };
        Ok((format!("bits({})", bare(&s)), self.domain_range(domain)))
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

    /// The local slot a bound introduces: one name, not a tuple.
    fn one_slot(&self, ctx: DefId, expr: &Expr, pattern: &Pattern) -> Result<usize, GenError> {
        match pattern {
            Pattern::Names(slots) => match slots.as_slice() {
                [slot] => Ok(*slot),
                [] | [_, _, ..] => Err(self.refuse(ctx, expr, "a bound of other than one name")),
            },
            Pattern::Tuple(_) => Err(self.refuse(ctx, expr, "a bound of a tuple <<x, y>>")),
        }
    }

    /// `\A` or `\E` over bounded sets, as `all` or `any`.
    pub(crate) fn quantifier(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let ExprKind::Quant {
            quantifier,
            bounds,
            body,
        } = &expr.kind
        else {
            return Err(GenError::Internal("a quantifier expected".to_owned()));
        };
        // `Quantifier` belongs to `tla-tools-ast`, which the workspace does not depend on.
        let method = match format!("{quantifier:?}").as_str() {
            "Exists" => "any",
            "Forall" => "all",
            _ => return Err(self.refuse(ctx, expr, "a temporal quantifier")),
        };
        self.nested(ctx, expr, bounds, body, env, method)
    }

    /// The quantifier `method` over `bounds`, outermost first, around `body`.
    fn nested(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        bounds: &[Bound],
        body: &Expr,
        env: &mut Env,
        method: &str,
    ) -> Result<Printed, GenError> {
        let Some((bound, inner_bounds)) = bounds.split_first() else {
            return self.ex(ctx, body, env, None);
        };
        let (it, range) = self.iter_of(ctx, &bound.set, env)?;
        let name = self.bound_name(ctx, env, &bound.set)?;
        let slot = self.one_slot(ctx, expr, &bound.pattern)?;
        env.bind(slot, name.clone(), RustType::Int(range));
        let (inner, _) = self.nested(ctx, expr, inner_bounds, body, env, method)?;
        self.release(&name);
        let param = if uses(&inner, &name) {
            name
        } else {
            "_".to_owned()
        };
        Ok((
            format!("{it}.{method}(|{param}| {})", bare(&inner)),
            RustType::Bool,
        ))
    }

    /// `CHOOSE x \in S : P(x)` as the first `x` in ascending order that satisfies `P`.
    pub(crate) fn choose(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let ExprKind::Choose { pattern, set, body } = &expr.kind else {
            return Err(GenError::Internal("a CHOOSE expected".to_owned()));
        };
        let Some(set) = set else {
            return Err(self.refuse(ctx, expr, "an unbounded CHOOSE"));
        };
        let slot = self.one_slot(ctx, expr, pattern)?;
        let (it, range) = self.iter_of(ctx, set, env)?;
        let name = self.bound_name(ctx, env, set)?;
        env.bind(slot, name.clone(), RustType::Int(range));
        let (b, _) = self.ex(ctx, body, env, None)?;
        self.release(&name);
        let b = self.least(&it, &name, &bare(&b))?;
        Ok((
            format!("witness({it}.find(|&{name}| {}))", bare(&b)),
            RustType::Int(range),
        ))
    }

    /// `P(v)` for a CHOOSE body `P(v) && (0..=(v - 1)).all(|x| !P(x))` over a domain that is
    /// exactly `0..len`: `find` visits it in ascending order, so its first witness has no smaller
    /// one in `0..v`. Over a subset or a domain with gaps the conjunct is kept.
    fn least(&self, it: &str, v: &str, body: &str) -> Result<String, GenError> {
        let dom = it.split('.').next().unwrap_or_default();
        let ascending = self.table.domains().get(dom).is_some_and(|vs| {
            vs.iter()
                .copied()
                .eq(0..i64::try_from(vs.len()).unwrap_or(0))
        });
        let tail = regex(&format!(
            r"^(.*) && \(0\.\.=\({v} - 1\)\)\.all\(\|(\w+)\| !(.*)\)$"
        ))?;
        let Some(m) = tail.captures(body) else {
            return Ok(body.to_owned());
        };
        let (Some(head), Some(x), Some(rest)) = (m.get(1), m.get(2), m.get(3)) else {
            return Ok(body.to_owned());
        };
        let renamed = regex(&format!(r"\b{}\b", x.as_str()))?
            .replace_all(rest.as_str(), v)
            .into_owned();
        if ascending && bare(&renamed) == bare(head.as_str()) {
            Ok(bare(head.as_str()))
        } else {
            Ok(body.to_owned())
        }
    }

    /// `{x \in S : P(x)}` as the bitset of the elements of `S` that satisfy `P`.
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
        let (it, range) = self.iter_of(ctx, &bound.set, env)?;
        let dom = self.domain(ctx, &bound.set)?;
        let name = self.bound_name(ctx, env, &bound.set)?;
        env.bind(slot, name.clone(), RustType::Int(range));
        let (p, _) = self.ex(ctx, pred, env, None)?;
        self.release(&name);
        let code = format!(
            "{it}.filter(|&{name}| {}).fold(0, |acc, x| acc | bit(x))",
            bare(&p)
        );
        Ok((code, RustType::Bits(dom)))
    }

    /// `[x \in S |-> e]` as `S.map(...)`, an array over the domain `S`, which is `0..len`.
    pub(crate) fn function(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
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
        if !(0_i64..).zip(&values).all(|(i, v)| i == *v) {
            return Err(self.refuse(ctx, expr, "a function over other than 0..n"));
        }
        let name = self.bound_name(ctx, env, &bound.set)?;
        env.bind(slot, name.clone(), RustType::Int(self.domain_range(&dom)));
        let (b, t) = self.ex(ctx, body, env, None)?;
        self.release(&name);
        let param = if uses(&b, &name) {
            name
        } else {
            "_".to_owned()
        };
        let code = format!("{dom}.map(|{param}| {})", t.store(&b));
        Ok((code, RustType::Array(dom, values.len(), Box::new(t))))
    }
}
