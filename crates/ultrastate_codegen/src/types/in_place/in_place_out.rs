// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Expressions that give a `NodeOut`, changing the node and giving the output alone.

use syn::{Expr, ExprCall, ExprStruct, Ident, Member, Stmt, parse_quote};

use super::in_place_syntax::{apart, block_of, ending_in, inner, is_variable, reads, sunk};
use super::{InPlace, Place};
use crate::GenError;

impl InPlace<'_> {
    /// `expr`, which gives a `NodeOut`, as code that changes `place`'s node and gives the output.
    pub(super) fn out(&mut self, expr: &Expr, place: &mut Place) -> Result<Expr, GenError> {
        let expr = inner(expr);
        let nodes = [place.node.clone()];
        if let Expr::If(branch) = expr
            && let Some((_, other)) = &branch.else_branch
        {
            let cond = self.read(&branch.cond, &nodes)?;
            let then = as_expr(&branch.then_branch);
            let then = block_of(self.out(&then, place)?);
            let other = self.out(other, place)?;
            return Ok(if_else(&cond, &then, other));
        }
        if let Expr::Match(branches) = expr {
            let mut branches = branches.clone();
            *branches.expr = self.read(&branches.expr, &nodes)?;
            for arm in &mut branches.arms {
                if let Some((_, guard)) = &mut arm.guard {
                    **guard = self.read(guard, &nodes)?;
                }
                *arm.body = self.out(&arm.body, place)?;
                arm.comma = Some(syn::token::Comma::default());
            }
            return Ok(Expr::Match(branches));
        }
        if let Expr::Block(block) = expr
            && let Some((Stmt::Expr(value, None), stmts)) = block.block.stmts.split_last()
        {
            let (kept, value) = sunk(stmts, value);
            let mut all = Vec::new();
            for stmt in &kept {
                all.push(self.read_stmt(stmt, &nodes)?);
            }
            return Ok(ending_in(all, self.out(&value, place)?));
        }
        if let Expr::Struct(made) = expr
            && let Some((node, out)) = parts(made)
        {
            let mut stmts = Vec::new();
            let changes = self.apply(node, place)?;
            let mut value = self.read(out, &nodes)?;
            if !changes.is_empty() && reads(out, &place.node) {
                let name = place.fresh("out");
                stmts.push(parse_quote!(let #name = #value;));
                value = parse_quote!(#name);
            }
            stmts.extend(apart(changes, std::slice::from_ref(&value)));
            return Ok(ending_in(stmts, value));
        }
        if let Expr::Call(call) = expr
            && let Some(name) = self.callee(&call.func)
            && let Some(at) = self.changed(&name)
        {
            return self.out_of_call(&name, at, call, place);
        }
        let value = self.read(expr, &nodes)?;
        let (node, next) = (&place.node.clone(), place.fresh("next"));
        Ok(parse_quote!({
            let #next = #value;
            *#node = #next.node;
            #next.out
        }))
    }

    /// The call `call` of the function `name`, whose parameter `at` is the node: the node changed
    /// as that argument says, then the version of the function that changes it. Every other argument
    /// that reads the node is computed before it changes.
    fn out_of_call(
        &mut self,
        name: &str,
        at: usize,
        call: &ExprCall,
        place: &mut Place,
    ) -> Result<Expr, GenError> {
        let node = place.node.clone();
        let nodes = [node.clone()];
        let changing = self.changing(name)?;
        let params = self.params(name);
        let mut stmts = Vec::new();
        let mut args: Vec<Expr> = Vec::new();
        let mut changes = Vec::new();
        for (k, arg) in call.args.iter().enumerate() {
            if k == at {
                changes = self.apply(arg, place)?;
                if changing.takes_node {
                    args.push(parse_quote!(#node));
                }
                continue;
            }
            let value = self.read(arg, &nodes)?;
            if reads(arg, &node) {
                let stem = params
                    .get(k)
                    .map_or_else(|| "value".to_owned(), Ident::to_string);
                let bound = place.fresh(&stem);
                stmts.push(parse_quote!(let #bound = #value;));
                args.push(parse_quote!(#bound));
            } else {
                args.push(value);
            }
        }
        stmts.extend(apart(changes, &args));
        let called = &changing.name;
        let value = changing
            .value
            .clone()
            .unwrap_or_else(|| parse_quote!(#called(#(#args),*)));
        Ok(ending_in(stmts, value))
    }

    /// The statement `stmt`, a binding, in which the variables `nodes` are references to nodes.
    pub(super) fn read_stmt(&mut self, stmt: &Stmt, nodes: &[Ident]) -> Result<Stmt, GenError> {
        let mut block = parse_quote!({ #stmt });
        self.read_block(&mut block, nodes)?;
        (block.stmts.pop()).ok_or_else(|| GenError::Internal("a statement lost".to_owned()))
    }
}

/// `block` as an expression.
pub(super) fn as_expr(block: &syn::Block) -> Expr {
    Expr::Block(parse_quote!(#block))
}

/// `if cond { then } else other`.
pub(super) fn if_else(cond: &Expr, then: &syn::Block, other: Expr) -> Expr {
    if let Expr::If(_) = other {
        return parse_quote!(if #cond #then else #other);
    }
    let other = block_of(other);
    parse_quote!(if #cond #then else #other)
}

/// The node and the output of the `NodeOut` that `made` builds; `None` when it has another field.
fn parts(made: &ExprStruct) -> Option<(&Expr, &Expr)> {
    let field = |name: &str| {
        (made.fields.iter())
            .find(|field| matches!(&field.member, Member::Named(member) if member == name))
            .map(|field| &field.expr)
    };
    let both = field("node").zip(field("out"));
    both.filter(|_| made.fields.len() == 2 && made.rest.is_none())
}

/// Whether `expr` is the node of `place` itself.
pub(super) fn is_unchanged(expr: &Expr, place: &Place) -> bool {
    is_variable(inner(expr), &place.node)
}
