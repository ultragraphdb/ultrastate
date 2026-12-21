// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Expressions that give the next node, as statements that change the node into it.

use syn::{BinOp, Expr, Stmt, parse_quote};

use super::in_place_out::{as_expr, if_else, is_unchanged};
use super::in_place_syntax::{inner, sunk};
use super::{InPlace, Place};
use crate::GenError;

impl InPlace<'_> {
    /// The statements that change `place`'s node into the value of `expr`, none when it is the node
    /// itself. A form without one of its own is computed and assigned whole.
    pub(super) fn apply(&mut self, expr: &Expr, place: &mut Place) -> Result<Vec<Stmt>, GenError> {
        if is_unchanged(expr, place) {
            return Ok(Vec::new());
        }
        let expr = inner(expr);
        let nodes = [place.node.clone()];
        if let Expr::If(branch) = expr
            && let Some((_, other)) = &branch.else_branch
        {
            let cond = self.read(&branch.cond, &nodes)?;
            let then = self.apply(&as_expr(&branch.then_branch), place)?;
            let other = self.apply(other, place)?;
            return Ok(match (then.is_empty(), other.is_empty()) {
                (true, true) => Vec::new(),
                (_, true) => vec![parse_quote!(if #cond { #(#then)* })],
                (true, false) => match negated(&cond) {
                    Some(not) => vec![parse_quote!(if #not { #(#other)* })],
                    None => vec![parse_quote!(if #cond {} else { #(#other)* })],
                },
                (false, false) => {
                    let whole = if_else(
                        &cond,
                        &parse_quote!({ #(#then)* }),
                        parse_quote!({ #(#other)* }),
                    );
                    vec![Stmt::Expr(whole, None)]
                }
            });
        }
        if let Expr::Match(branches) = expr {
            let mut branches = branches.clone();
            *branches.expr = self.read(&branches.expr, &nodes)?;
            for arm in &mut branches.arms {
                if let Some((_, guard)) = &mut arm.guard {
                    **guard = self.read(guard, &nodes)?;
                }
                let stmts = self.apply(&arm.body, place)?;
                *arm.body = parse_quote!({ #(#stmts)* });
            }
            return Ok(vec![Stmt::Expr(Expr::Match(branches), None)]);
        }
        if let Expr::Block(block) = expr {
            if let Some(stmts) = self.update(&block.block, place)? {
                return Ok(stmts);
            }
            if let Some((Stmt::Expr(value, None), stmts)) = block.block.stmts.split_last()
                && !matches!(stmts, [Stmt::Local(first), ..] if is_mutable(first))
            {
                let (kept, value) = sunk(stmts, value);
                let mut all = Vec::new();
                for stmt in &kept {
                    all.push(self.read_stmt(stmt, &nodes)?);
                }
                all.extend(self.apply(&value, place)?);
                return Ok(all);
            }
        }
        let (node, value) = (&place.node, self.read(expr, &nodes)?);
        Ok(vec![parse_quote!(*#node = #value;)])
    }
}

/// Whether `local` binds a variable that later statements assign to.
fn is_mutable(local: &syn::Local) -> bool {
    matches!(&local.pat, syn::Pat::Ident(name) if name.mutability.is_some())
}

/// The condition that holds when the comparison `cond` for equality does not.
fn negated(cond: &Expr) -> Option<Expr> {
    let Expr::Binary(compared) = cond else {
        return None;
    };
    let mut other = compared.clone();
    other.op = match compared.op {
        BinOp::Eq(_) => parse_quote!(!=),
        BinOp::Ne(_) => parse_quote!(==),
        _ => return None,
    };
    Some(Expr::Binary(other))
}
