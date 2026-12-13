// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Bound, DefId, Expr, ExprKind};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, uses};
use crate::utils::tidy::regex;
use crate::{GenError, RustType};

impl Printer<'_> {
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
        let (it, range, _) = self.iter_of(ctx, &bound.set, env)?;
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
        let (it, range, dom) = self.iter_of(ctx, set, env)?;
        let name = self.bound_name(ctx, env, set)?;
        env.bind(slot, name.clone(), RustType::Int(range));
        let (b, _) = self.ex(ctx, body, env, None)?;
        self.release(&name);
        let ascending = it.ends_with(".iter().copied()") && self.is_zero_based(dom.as_deref());
        let b = least(ascending, &name, &bare(&b))?;
        Ok((
            format!("witness({it}.find(|&{name}| {}))", bare(&b)),
            RustType::Int(range),
        ))
    }

    /// Whether the domain constant `dom` holds exactly `0..len`.
    fn is_zero_based(&self, dom: Option<&str>) -> bool {
        dom.and_then(|d| self.table.domains().get(d))
            .is_some_and(|vs| {
                vs.iter()
                    .copied()
                    .eq(0..i64::try_from(vs.len()).unwrap_or(0))
            })
    }
}

/// `P(v)` for a CHOOSE body `P(v) && (0..=(v - 1)).all(|x| !P(x))` when the iteration is
/// `ascending`, over a domain that is exactly `0..len`: `find` visits it in ascending order, so
/// its first witness has no smaller one in `0..v`. Otherwise, as over a bitset or a domain with
/// gaps, the conjunct is kept.
fn least(ascending: bool, v: &str, body: &str) -> Result<String, GenError> {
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
