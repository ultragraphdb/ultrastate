// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the derivation asks of a piece of Rust, and the pieces it builds.

use std::collections::BTreeSet;

use syn::visit::{self, Visit};
use syn::{Block, Expr, Ident, Local, Macro, Pat, Stmt, parse_quote};

/// Every identifier of `piece`, those in its macros too.
pub(super) fn identifiers<T: quote::ToTokens>(piece: &T) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    collect(piece.to_token_stream(), &mut found);
    found
}

fn collect(tokens: proc_macro2::TokenStream, found: &mut BTreeSet<String>) {
    for token in tokens {
        match token {
            proc_macro2::TokenTree::Group(group) => collect(group.stream(), found),
            proc_macro2::TokenTree::Ident(ident) => drop(found.insert(ident.to_string())),
            proc_macro2::TokenTree::Punct(_) | proc_macro2::TokenTree::Literal(_) => {}
        }
    }
}

/// The names that the patterns of a piece of code bind.
#[derive(Default)]
struct Bound(BTreeSet<String>);

impl<'ast> Visit<'ast> for Bound {
    fn visit_pat_ident(&mut self, name: &'ast syn::PatIdent) {
        let _new = self.0.insert(name.ident.to_string());
        visit::visit_pat_ident(self, name);
    }
}

/// The names that the statements `stmts` and the blocks and closures in them bind.
pub(super) fn bound_in(stmts: &[Stmt]) -> BTreeSet<String> {
    let mut found = Bound::default();
    stmts.iter().for_each(|stmt| found.visit_stmt(stmt));
    found.0
}

/// The names that the blocks, arms and closures of `expr` bind.
fn bound_by(expr: &Expr) -> BTreeSet<String> {
    let mut found = Bound::default();
    found.visit_expr(expr);
    found.0
}

/// `changes`, followed by code that holds `after`: in a block of their own when they bind a name
/// that `after` uses, which would otherwise name another value there.
pub(super) fn apart(changes: Vec<Stmt>, after: &[Expr]) -> Vec<Stmt> {
    let locals: BTreeSet<String> = (changes.iter())
        .filter_map(|stmt| binding(stmt).map(|(name, _)| name.to_string()))
        .collect();
    if (after.iter()).any(|expr| !locals.is_disjoint(&identifiers(expr))) {
        return vec![parse_quote!({ #(#changes)* })];
    }
    changes
}

/// Whether `expr` is the variable `name` alone.
pub(super) fn is_variable(expr: &Expr, name: &Ident) -> bool {
    matches!(expr, Expr::Path(path) if path.path.is_ident(name))
}

/// The variables a piece of code reads.
#[derive(Default)]
struct Variables(BTreeSet<String>);

impl<'ast> Visit<'ast> for Variables {
    fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
        if let Some(name) = path.path.get_ident() {
            let _new = self.0.insert(name.to_string());
        }
    }

    fn visit_macro(&mut self, call: &'ast Macro) {
        self.0.extend(identifiers(call));
    }
}

/// Whether `block` reads the variable `name`.
pub(super) fn mentions(block: &Block, name: &Ident) -> bool {
    let mut found = Variables::default();
    visit::visit_block(&mut found, block);
    found.0.contains(&name.to_string())
}

/// Whether `expr` reads the variable `name`.
pub(super) fn reads(expr: &Expr, name: &Ident) -> bool {
    let mut found = Variables::default();
    found.visit_expr(expr);
    found.0.contains(&name.to_string())
}

/// `expr` as the block of a body or a branch.
pub(super) fn block_of(expr: Expr) -> Block {
    match expr {
        Expr::Block(block) if block.attrs.is_empty() && block.label.is_none() => block.block,
        other => parse_quote!({ #other }),
    }
}

/// The value of `stmts` followed by `value`.
pub(super) fn ending_in(stmts: Vec<Stmt>, value: Expr) -> Expr {
    if stmts.is_empty() {
        return value;
    }
    let Block {
        stmts: last,
        brace_token,
    } = block_of(value);
    let stmts = stmts.into_iter().chain(last).collect();
    let block = Block { brace_token, stmts };
    Expr::Block(parse_quote!(#block))
}

/// The expression in the parentheses or the block of one expression that `expr` is.
pub(super) fn inner(expr: &Expr) -> &Expr {
    match expr {
        Expr::Paren(paren) => inner(&paren.expr),
        Expr::Group(group) => inner(&group.expr),
        Expr::Block(block) => match block.block.stmts.as_slice() {
            [Stmt::Expr(only, None)] => inner(only),
            _ => expr,
        },
        _ => expr,
    }
}

/// The name and value of `let name = value;`, the name perhaps `mut`.
pub(super) fn binding(stmt: &Stmt) -> Option<(&Ident, &Expr)> {
    let Stmt::Local(Local {
        pat: Pat::Ident(name),
        init: Some(init),
        ..
    }) = stmt
    else {
        return None;
    };
    (init.diverge.is_none() && name.subpat.is_none()).then_some((&name.ident, &*init.expr))
}

/// `stmts` and `value` with each leading binding that the condition of `value`, an `if` or a
/// `match`, does not read moved into the branches that do: operators are pure and total, so a
/// value computed where it is read is the same, and one no branch taken reads is not computed. A
/// binding stays when a branch binds its name or one its value uses.
pub(super) fn sunk(stmts: &[Stmt], value: &Expr) -> (Vec<Stmt>, Expr) {
    let mut value = value.clone();
    let mut kept: Vec<Stmt> = Vec::new();
    for stmt in stmts.iter().rev() {
        let sinks = binding(stmt).is_some_and(|(name, _)| {
            let read_first = match &value {
                Expr::If(branch) => reads(&branch.cond, name),
                Expr::Match(branches) => {
                    let guards = branches.arms.iter().filter_map(|arm| arm.guard.as_ref());
                    reads(&branches.expr, name) || guards.into_iter().any(|(_, g)| reads(g, name))
                }
                _ => true,
            };
            let mut used = identifiers(stmt);
            let _new = used.insert(name.to_string());
            !read_first
                && used.is_disjoint(&bound_by(&value))
                && used.is_disjoint(&bound_in(&kept))
                && !kept
                    .iter()
                    .any(|later| binding(later).is_none_or(|(_, v)| reads(v, name)))
        });
        match binding(stmt) {
            Some((name, _)) if sinks => sink(stmt, name, &mut value),
            _ => kept.insert(0, stmt.clone()),
        }
    }
    (kept, value)
}

/// Puts the binding `stmt` of `name` at the head of each branch of `value` that reads it.
fn sink(stmt: &Stmt, name: &Ident, value: &mut Expr) {
    let into = |branch: &mut Expr| {
        if reads(branch, name) {
            let stmts = vec![stmt.clone()];
            let taken = std::mem::replace(branch, parse_quote!(()));
            *branch = ending_in(stmts, taken);
        }
    };
    match value {
        Expr::If(branch) => {
            if mentions(&branch.then_branch, name) {
                branch.then_branch.stmts.insert(0, stmt.clone());
            }
            if let Some((_, other)) = &mut branch.else_branch {
                into(other);
            }
        }
        Expr::Match(branches) => {
            for arm in &mut branches.arms {
                into(&mut arm.body);
            }
        }
        _ => {}
    }
}
