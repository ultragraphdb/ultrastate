// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `[s EXCEPT ...]`, printed as `{ let mut r = s; r.f = v; r }`, as assignments to the node itself.
//!
//! A value of the copy's block reads the node as it was, `s`, or the copy as the updates so far left
//! it, `r`. In place the two are one, so a read of a field of `s` that an earlier update has
//! written, or that the update borrows, is taken before the first update.

use std::collections::BTreeSet;

use syn::visit::Visit;
use syn::visit_mut::{self, VisitMut};
use syn::{Block, Expr, Ident, Member, Pat, Stmt, parse_quote};

use super::in_place_syntax::{binding, bound_in, is_variable, mentions, reads};
use super::{InPlace, Place};
use crate::GenError;

/// The updates of one block.
struct Update<'a, 'f> {
    in_place: &'a mut InPlace<'f>,
    place: &'a mut Place,
    /// The copy the block updates.
    copy: Ident,
    /// The fields updated so far.
    written: BTreeSet<String>,
    /// The variables the block binds.
    locals: Vec<Ident>,
    /// What is computed before the first update.
    before: Vec<Stmt>,
}

impl InPlace<'_> {
    /// The updates of `block` on `place`'s node; `None` when `block` is no update of a copy of the
    /// node.
    pub(super) fn update(
        &mut self,
        block: &Block,
        place: &mut Place,
    ) -> Result<Option<Vec<Stmt>>, GenError> {
        let [first, updates @ .., Stmt::Expr(last, None)] = block.stmts.as_slice() else {
            return Ok(None);
        };
        let Some((copy, base)) = binding(first) else {
            return Ok(None);
        };
        if !is_variable(base, &place.node) || !is_variable(last, copy) {
            return Ok(None);
        }
        // Another variable of the copy's name is not the node.
        if bound_in(updates).contains(&copy.to_string()) {
            return Ok(None);
        }
        let mut update = Update {
            in_place: self,
            place,
            copy: copy.clone(),
            written: BTreeSet::new(),
            locals: Vec::new(),
            before: Vec::new(),
        };
        let mut stmts = Vec::new();
        for stmt in updates {
            let Some(updated) = update.stmt(stmt)? else {
                return Ok(None);
            };
            stmts.push(updated);
        }
        let mut all = update.before;
        all.extend(stmts);
        Ok(Some(swapped(all)))
    }
}

/// `stmts` with each exchange of two places through a third, `let v = a; a = b; b = v;`, as a swap, unless
/// a later statement reads `v`.
fn swapped(stmts: Vec<Stmt>) -> Vec<Stmt> {
    let mut all = stmts;
    let mut at = 0;
    while let Some([first, second, third, rest @ ..]) = all.get(at..) {
        if let Some((kept, a)) = binding(first)
            && let (Some((to, b)), Some((from, last))) = (assigned(second), assigned(third))
            && to == a
            && from == b
            && is_variable(last, kept)
            && !mentions(&parse_quote!({ #(#rest)* }), kept)
        {
            let swap = parse_quote!(core::mem::swap(&mut #a, &mut #b););
            drop(all.splice(at..at + 3, [swap]));
        }
        at += 1;
    }
    all
}

/// The place and the value of the assignment `stmt`.
fn assigned(stmt: &Stmt) -> Option<(&Expr, &Expr)> {
    match stmt {
        Stmt::Expr(Expr::Assign(assign), _) => Some((&*assign.left, &*assign.right)),
        _ => None,
    }
}

impl Update<'_, '_> {
    /// The statement `stmt` of the block, on the node; `None` for a form that is no update.
    fn stmt(&mut self, stmt: &Stmt) -> Result<Option<Stmt>, GenError> {
        if let Some((name, value)) = binding(stmt) {
            let value = self.value(value)?;
            self.locals.push(name.clone());
            return Ok(Some(parse_quote!(let #name = #value;)));
        }
        let Stmt::Expr(expr, _) = stmt else {
            return Ok(None);
        };
        if let Expr::Assign(assign) = expr {
            let value = self.value(&assign.right)?;
            let left = self.place(&assign.left);
            return Ok(Some(parse_quote!(#left = #value;)));
        }
        if let Expr::If(branch) = expr
            && branch.else_branch.is_none()
            && let Expr::Let(found) = &*branch.cond
            && let Pat::TupleStruct(some) = &*found.pat
            && let (Some(Pat::Ident(slot)), 1) = (some.elems.first(), some.elems.len())
        {
            let Some(entry) = self.entry(&found.expr)? else {
                return Ok(None);
            };
            self.locals.push(slot.ident.clone());
            let mut stmts = Vec::new();
            for inside in &branch.then_branch.stmts {
                let Some(updated) = self.stmt(inside)? else {
                    return Ok(None);
                };
                stmts.push(updated);
            }
            let pat = &found.pat;
            return Ok(Some(parse_quote!(if let #pat = #entry { #(#stmts)* })));
        }
        Ok(None)
    }

    /// The entry `at_mut(&mut r.f, k)` or `r.f.item_mut(k)` of the copy, on the node: the key
    /// first, then the field, which is written from here on.
    fn entry(&mut self, expr: &Expr) -> Result<Option<Expr>, GenError> {
        if let Expr::Call(call) = expr
            && let (Some(Expr::Reference(array)), Some(key), 2) =
                (call.args.first(), call.args.get(1), call.args.len())
            && array.mutability.is_some()
        {
            let key = self.value(key)?;
            let (func, array) = (&call.func, self.place(&array.expr));
            return Ok(Some(parse_quote!(#func(&mut #array, #key))));
        }
        if let Expr::MethodCall(call) = expr
            && let (Some(key), 1) = (call.args.first(), call.args.len())
        {
            let key = self.value(key)?;
            let (name, items) = (&call.method, self.place(&call.receiver));
            return Ok(Some(parse_quote!(#items.#name(#key))));
        }
        Ok(None)
    }

    /// The place `expr`, a field of the copy or an entry of one, on the node; a field counts as
    /// written.
    fn place(&mut self, expr: &Expr) -> Expr {
        if let Some(field) = field_of(expr, &self.copy) {
            let _new = self.written.insert(field);
        }
        self.renamed(expr)
    }

    /// `expr` with the node in place of the copy.
    fn renamed(&self, expr: &Expr) -> Expr {
        let mut renamed = expr.clone();
        let to = &self.place.node;
        Rename {
            from: &self.copy,
            to: &parse_quote!(#to),
        }
        .visit_expr_mut(&mut renamed);
        renamed
    }

    /// The value `expr`, whose reads of the node find it as it was before the first update.
    fn value(&mut self, expr: &Expr) -> Result<Expr, GenError> {
        let node = self.place.node.clone();
        let mut uses = Uses {
            node: &node,
            fields: BTreeSet::new(),
            whole: false,
        };
        uses.visit_expr(expr);
        let changed: Vec<&String> = uses.fields.intersection(&self.written).collect();
        let is_changed = !changed.is_empty() || (uses.whole && !self.written.is_empty());
        let nodes = [node.clone()];
        if !is_changed {
            let read = self.in_place.read(expr, &nodes)?;
            return Ok(self.renamed(&read));
        }
        let is_bound = reads(expr, &self.copy) || self.locals.iter().any(|name| reads(expr, name));
        if !is_bound {
            let (value, name) = (self.in_place.read(expr, &nodes)?, self.place.fresh("value"));
            self.before.push(parse_quote!(let #name = #value;));
            return Ok(parse_quote!(#name));
        }
        // The value also reads what the block binds, so what it reads of the node is kept instead:
        // the node, whose copy is one variable, as the printed functions take it.
        let kept = self.place.fresh("before");
        self.before.push(parse_quote!(let #kept = *#node;));
        let mut value = expr.clone();
        Rename {
            from: &node,
            to: &parse_quote!(#kept),
        }
        .visit_expr_mut(&mut value);
        Ok(self.renamed(&value))
    }
}

/// The field of the variable `of` that the place `expr` lies in.
fn field_of(expr: &Expr, of: &Ident) -> Option<String> {
    let Expr::Field(field) = expr else {
        return None;
    };
    if !is_variable(&field.base, of) {
        return field_of(&field.base, of);
    }
    match &field.member {
        Member::Named(name) => Some(name.to_string()),
        Member::Unnamed(_) => None,
    }
}

/// The uses of the node in a value: its fields read, and whether it is used whole.
struct Uses<'a> {
    node: &'a Ident,
    fields: BTreeSet<String>,
    whole: bool,
}

impl<'ast> Visit<'ast> for Uses<'_> {
    fn visit_expr(&mut self, expr: &'ast Expr) {
        if let Expr::Field(field) = expr
            && is_variable(&field.base, self.node)
            && let Member::Named(name) = &field.member
        {
            let _new = self.fields.insert(name.to_string());
        } else if is_variable(expr, self.node) {
            self.whole = true;
        } else {
            syn::visit::visit_expr(self, expr);
        }
    }

    fn visit_macro(&mut self, _: &'ast syn::Macro) {
        self.whole = true;
    }
}

/// Puts `to` in place of the variable `from`.
struct Rename<'a> {
    from: &'a Ident,
    to: &'a Expr,
}

impl VisitMut for Rename<'_> {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if is_variable(expr, self.from) {
            *expr = self.to.clone();
        } else {
            visit_mut::visit_expr_mut(self, expr);
        }
    }
}
