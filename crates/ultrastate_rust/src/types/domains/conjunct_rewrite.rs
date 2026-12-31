// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Rewrites applied field expressions (`f s x`) to a single placeholder for codomain parsing.

use super::conjunct_match::{match_applied_prefix, TargetMode};
use crate::{Arg, AstTerm, Binder, MatchBranch, RustGenError};

pub(super) fn rewrite_applied_field(
    owner: &str,
    term: &AstTerm,
    mode: TargetMode<'_>,
    idx_var: &str,
    found: &mut Option<String>,
) -> Result<AstTerm, RustGenError> {
    match term {
        AstTerm::App {
            head,
            args,
            explicit_implicit,
        } => rewrite_app(owner, head, args, *explicit_implicit, mode, idx_var, found),
        AstTerm::Forall { binders, body } => {
            let mut new_binders = Vec::with_capacity(binders.len());
            for b in binders {
                new_binders.push(Binder::new(
                    b.name().to_owned(),
                    rewrite_applied_field(owner, b.ty(), mode, idx_var, found)?,
                    b.implicit(),
                ));
            }
            Ok(AstTerm::Forall {
                binders: new_binders,
                body: Box::new(rewrite_applied_field(owner, body, mode, idx_var, found)?),
            })
        }
        AstTerm::Let {
            name,
            ty,
            value,
            body,
        } => rewrite_let(owner, name, ty, value, body, mode, idx_var, found),
        AstTerm::Match {
            scrutinee,
            has_as,
            ret,
            branches,
        } => rewrite_match(
            owner, scrutinee, *has_as, ret, branches, mode, idx_var, found,
        ),
        AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => Ok(term.clone()),
    }
}

fn rewrite_app(
    owner: &str,
    head: &AstTerm,
    args: &[Arg],
    explicit_implicit: bool,
    mode: TargetMode<'_>,
    idx_var: &str,
    found: &mut Option<String>,
) -> Result<AstTerm, RustGenError> {
    if let Some((target, rest_args)) = match_applied_prefix(head, args, mode, idx_var) {
        if let Some(prev) = found.as_deref() {
            if prev != target {
                return Err(RustGenError::at(
                    owner,
                    format!("quantified conjunct mixes fields `{prev}` and `{target}`"),
                ));
            }
        }
        *found = Some(target);
        if rest_args.is_empty() {
            return Ok(AstTerm::Ident("__val".to_owned()));
        }
        let mut new_args = Vec::with_capacity(rest_args.len());
        for a in rest_args {
            new_args.push(Arg::new(rewrite_applied_field(
                owner,
                a.term(),
                mode,
                idx_var,
                found,
            )?));
        }
        return Ok(AstTerm::App {
            head: Box::new(AstTerm::Ident("__val".to_owned())),
            args: new_args,
            explicit_implicit,
        });
    }
    let new_head = rewrite_applied_field(owner, head, mode, idx_var, found)?;
    let mut new_args = Vec::with_capacity(args.len());
    for a in args {
        new_args.push(Arg::new(rewrite_applied_field(
            owner,
            a.term(),
            mode,
            idx_var,
            found,
        )?));
    }
    Ok(AstTerm::App {
        head: Box::new(new_head),
        args: new_args,
        explicit_implicit,
    })
}

#[expect(
    clippy::too_many_arguments,
    reason = "Let rewriting helper forwards AST components and target context"
)]
fn rewrite_let(
    owner: &str,
    name: &str,
    ty: &Option<Box<AstTerm>>,
    value: &AstTerm,
    body: &AstTerm,
    mode: TargetMode<'_>,
    idx_var: &str,
    found: &mut Option<String>,
) -> Result<AstTerm, RustGenError> {
    Ok(AstTerm::Let {
        name: name.to_owned(),
        ty: match ty {
            Some(t) => Some(Box::new(rewrite_applied_field(
                owner, t, mode, idx_var, found,
            )?)),
            None => None,
        },
        value: Box::new(rewrite_applied_field(owner, value, mode, idx_var, found)?),
        body: Box::new(rewrite_applied_field(owner, body, mode, idx_var, found)?),
    })
}

#[expect(
    clippy::too_many_arguments,
    reason = "Match rewriting helper forwards AST components and target context"
)]
fn rewrite_match(
    owner: &str,
    scrutinee: &AstTerm,
    has_as: bool,
    ret: &Option<Box<AstTerm>>,
    branches: &[MatchBranch],
    mode: TargetMode<'_>,
    idx_var: &str,
    found: &mut Option<String>,
) -> Result<AstTerm, RustGenError> {
    let mut new_branches = Vec::with_capacity(branches.len());
    for br in branches {
        new_branches.push(MatchBranch::new(
            br.constructor().to_owned(),
            br.binders().to_vec(),
            rewrite_applied_field(owner, br.body(), mode, idx_var, found)?,
        ));
    }
    Ok(AstTerm::Match {
        scrutinee: Box::new(rewrite_applied_field(
            owner, scrutinee, mode, idx_var, found,
        )?),
        has_as,
        ret: match ret {
            Some(r) => Some(Box::new(rewrite_applied_field(
                owner, r, mode, idx_var, found,
            )?)),
            None => None,
        },
        branches: new_branches,
    })
}
