// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Bound, DefId, Expr, ExprKind, Pattern};

use super::{Printed, Printer};
use crate::types::const_value::ConstValue;
use crate::types::env::Env;
use crate::utils::code::{bare, uses};
use crate::utils::tidy::regex;
use crate::{GenError, IntRange, RustType, SetElement};

/// What a quantifier binds a local to.
enum Element {
    /// A value of this type.
    One(RustType),
    /// A tuple whose items lie in these ranges, read as `x[i]`.
    Tuple(Vec<IntRange>),
}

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
        let (it, element) = match self.elements_of(ctx, &bound.set, env)? {
            Some(found) => found,
            None => {
                let found = self.iter_of(ctx, &bound.set, env)?;
                (found.code, Element::One(RustType::Int(found.range)))
            }
        };
        let count = match &bound.pattern {
            Pattern::Names(slots) => slots.len(),
            Pattern::Tuple(_) => 1,
        };
        let names = self.bound_names(ctx, env, &bound.set, count)?;
        let slots = self.slots(ctx, expr, &bound.pattern)?;
        for (slot, name) in slots.iter().zip(&names) {
            match &element {
                Element::One(ty) => env.bind(*slot, name.clone(), ty.clone()),
                Element::Tuple(ranges) => env.bind_tuple(*slot, name.clone(), ranges.clone()),
            }
        }
        let (mut code, _) = self.nested(ctx, expr, inner_bounds, body, env, method)?;
        for name in names.iter().rev() {
            self.release(name);
            let param = if uses(&code, name) { name } else { "_" };
            code = format!("{it}.{method}(|{param}| {})", bare(&code));
        }
        Ok((code, RustType::Bool))
    }

    /// An iterator over a state variable `set` whose value is a set of a union's values or of
    /// tuples, and what a local bound to one is; `None` for any other set.
    fn elements_of(
        &mut self,
        ctx: DefId,
        set: &Expr,
        env: &mut Env,
    ) -> Result<Option<(String, Element)>, GenError> {
        if !matches!(set.kind, ExprKind::Var(_)) {
            return Ok(None);
        }
        let (code, ty) = self.ex(ctx, set, env, None)?;
        let RustType::Subset(name, _) = ty else {
            return Ok(None);
        };
        let element = match self.table.set_element(&name)? {
            SetElement::Union(union) => Element::One(RustType::union(union)),
            SetElement::Tuple(ranges) => Element::Tuple(ranges.clone()),
        };
        Ok(Some((format!("{code}.iter()"), element)))
    }

    /// `CHOOSE x \in S : P(x)` as the first `x` in ascending order that satisfies `P`, or the
    /// last in a reverse scan when `P` asks for the greatest.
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
        let found = self.iter_of(ctx, set, env)?;
        let (it, range) = (found.code, found.range);
        let name = self.bound_name(ctx, env, set)?;
        env.bind(slot, name.clone(), RustType::Int(range));
        let (b, _) = self.ex(ctx, body, env, None)?;
        self.release(&name);
        let span = found.constant.as_deref().and_then(|d| self.span(d));
        let b = bare(&b);
        let (it, b) = match self.greatest(span.map(|(_, hi)| hi), &name, &b)? {
            Some(head) => (format!("{it}.rev()"), head),
            None => (it, least(span.is_some_and(|(lo, _)| lo == 0), &name, &b)?),
        };
        Ok((
            format!("witness({it}.find(|&{name}| {}))", bare(&b)),
            RustType::Int(range),
        ))
    }

    /// The least and greatest value of the domain constant `dom` when it holds every integer
    /// between them, in ascending order.
    fn span(&self, dom: &str) -> Option<(i64, i64)> {
        let vs = self.table.domains().get(dom)?;
        let (lo, hi) = (*vs.first()?, *vs.last()?);
        (0_i64..)
            .zip(vs)
            .all(|(i, v)| lo.checked_add(i) == Some(*v))
            .then_some((lo, hi))
    }

    /// `P(v)` for a CHOOSE body `P(v) && ((v + 1)..=M).all(|x| !P(x))` when `top` is the greatest
    /// value of a domain without gaps, iterated ascending, and `M` is `top` as a literal or a
    /// constant: a reverse scan visits the domain in descending order, so its first witness has no
    /// greater one in `v + 1..=top`. `None` for any other body or domain.
    fn greatest(&self, top: Option<i64>, v: &str, body: &str) -> Result<Option<String>, GenError> {
        let Some(top) = top else {
            return Ok(None);
        };
        let tail = regex(&format!(
            r"^(.*) && \(\({v} \+ 1\)\.\.=(\w+)\)\.all\(\|(\w+)\| !(.*)\)$"
        ))?;
        let Some(m) = tail.captures(body) else {
            return Ok(None);
        };
        let (Some(head), Some(hi), Some(x), Some(rest)) = (m.get(1), m.get(2), m.get(3), m.get(4))
        else {
            return Ok(None);
        };
        if self.int_value(hi.as_str()) != Some(top) {
            return Ok(None);
        }
        let head = head.as_str();
        Ok(negates(x.as_str(), rest.as_str(), v, head)?.then(|| bare(head)))
    }

    /// The value of `code`: an integer literal, or the name of an integer constant of the model
    /// or a constant operator met.
    fn int_value(&self, code: &str) -> Option<i64> {
        code.parse().ok().or_else(|| {
            self.consts
                .iter()
                .chain(&self.sentinels)
                .find(|c| c.name == code)
                .and_then(|c| match c.value {
                    ConstValue::Int(value) => Some(value),
                    ConstValue::Bool(_) => None,
                })
        })
    }
}

/// `P(v)` for a CHOOSE body `P(v) && (0..=(v - 1)).all(|x| !P(x))` when `zero_based`: the
/// iteration is ascending over a domain that is exactly `0..len`, so `find`'s first witness has no
/// smaller one in `0..v`. Otherwise, as over a bitset or a domain with gaps, the conjunct is kept.
fn least(zero_based: bool, v: &str, body: &str) -> Result<String, GenError> {
    let tail = regex(&format!(
        r"^(.*) && \(0\.\.=\({v} - 1\)\)\.all\(\|(\w+)\| !(.*)\)$"
    ))?;
    let Some(m) = tail.captures(body) else {
        return Ok(body.to_owned());
    };
    let (Some(head), Some(x), Some(rest)) = (m.get(1), m.get(2), m.get(3)) else {
        return Ok(body.to_owned());
    };
    if zero_based && negates(x.as_str(), rest.as_str(), v, head.as_str())? {
        Ok(bare(head.as_str()))
    } else {
        Ok(body.to_owned())
    }
}

/// Whether the conjunct `!rest` over `x` negates the predicate `head` over `v`: `rest` does not
/// use `v`, and with `x` renamed to `v` it is `head`.
fn negates(x: &str, rest: &str, v: &str, head: &str) -> Result<bool, GenError> {
    let renamed = regex(&format!(r"\b{x}\b"))?.replace_all(rest, v);
    Ok(!uses(rest, v) && bare(&renamed) == bare(head))
}
