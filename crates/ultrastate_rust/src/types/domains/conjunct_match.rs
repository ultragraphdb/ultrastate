// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Low-level Gallina term matchers and beta-unfolding helpers for domain conjunct parsing.

use std::collections::BTreeMap;

use super::eval::ConstEnv;
use crate::{AstTerm, PrintedDef, PrintedSpec, RustGenError};

pub(super) const PROOF_PREFIX: &str = "Proof.Spec.";
pub(super) const LOGIC_AND: &str = "Corelib.Init.Logic.and";
pub(super) const LOGIC_OR: &str = "Corelib.Init.Logic.or";
pub(super) const LOGIC_EQ: &str = "Corelib.Init.Logic.eq";
pub(super) const LOGIC_TRUE: &str = "Corelib.Init.Logic.True";
pub(super) const LOGIC_FALSE: &str = "Corelib.Init.Logic.False";
pub(super) const Z_LE: &str = "Stdlib.ZArith.BinInt.Z.le";
pub(super) const Z_LT: &str = "Stdlib.ZArith.BinInt.Z.lt";
pub(super) const LIST_IN: &str = "Stdlib.Lists.List.In";
pub(super) const MEMBER: &str = "UltraState.Majority.Member";
pub(super) const MEMBERS: &str = "UltraState.Majority.members";
pub(super) const SUBSET_OF: &str = "UltraState.Finite.SubsetOf";
pub(super) const ZR: &str = "UltraState.Ranges.zr";
pub(super) const SEQ_LEN: &str = "UltraState.Sequences.len";
pub(super) const IS_TABLE: &str = "UltraState.Tables.is_table";

/// Identifies how a predicate refers to the field(s) or argument(s) being constrained.
#[derive(Clone, Copy)]
pub(super) enum TargetMode<'a> {
    /// Record predicate `fun s => ...`: matches projections `Proof.Spec.<field> s`.
    Record(&'a str),
    /// Match-branch or quantifier body: matches any identifier in the slice.
    Binders(&'a [String]),
}

impl TargetMode<'_> {
    pub(super) fn single_self(self) -> Option<String> {
        match self {
            Self::Record(s) => Some(s.to_owned()),
            Self::Binders([s]) => Some(s.clone()),
            Self::Binders(_) => None,
        }
    }
}

pub(super) fn flatten_and<'a>(term: &'a AstTerm, out: &mut Vec<&'a AstTerm>) {
    if let Some((a, b)) = as_bin(term, LOGIC_AND) {
        flatten_and(a, out);
        flatten_and(b, out);
    } else {
        out.push(term);
    }
}

pub(super) fn unfold_pred(spec: &PrintedSpec, term: &AstTerm, depth: usize) -> AstTerm {
    if depth >= 16 {
        return term.clone();
    }
    if let AstTerm::App { head, args, .. } = term {
        if let AstTerm::Ident(qname) = head.as_ref() {
            if let Some(short) = qname.strip_prefix(PROOF_PREFIX) {
                if !short.ends_with("OK") {
                    if let Some(PrintedDef::Definition { body, .. }) = spec.get(short) {
                        if let Some(applied) = beta_apply(body, args) {
                            return unfold_pred(spec, &applied, depth + 1);
                        }
                    }
                }
            }
        }
    }
    term.clone()
}

fn beta_apply(body: &AstTerm, args: &[crate::Arg]) -> Option<AstTerm> {
    let mut cur = body;
    let mut binders = Vec::new();
    while let AstTerm::Fun {
        binders: group,
        body: next,
    } = cur
    {
        binders.extend(group.iter().cloned());
        cur = next;
    }
    if binders.len() != args.len() {
        return None;
    }
    let mut subst = BTreeMap::new();
    for (b, a) in binders.iter().zip(args) {
        if b.name() != "_" {
            let _prev = subst.insert(b.name().to_owned(), a.term().clone());
        }
    }
    Some(subst_term(cur, &subst))
}

fn subst_term(term: &AstTerm, subst: &BTreeMap<String, AstTerm>) -> AstTerm {
    if subst.is_empty() {
        return term.clone();
    }
    match term {
        AstTerm::Ident(name) => subst.get(name).cloned().unwrap_or_else(|| term.clone()),
        AstTerm::App {
            head,
            args,
            explicit_implicit,
        } => AstTerm::App {
            head: Box::new(subst_term(head, subst)),
            args: args
                .iter()
                .map(|a| crate::Arg::new(subst_term(a.term(), subst)))
                .collect(),
            explicit_implicit: *explicit_implicit,
        },
        AstTerm::Forall { binders, body } => {
            let (new_binders, next_subst) = subst_binders(binders, subst);
            AstTerm::Forall {
                binders: new_binders,
                body: Box::new(subst_term(body, &next_subst)),
            }
        }
        AstTerm::Fun { binders, body } => {
            let (new_binders, next_subst) = subst_binders(binders, subst);
            AstTerm::Fun {
                binders: new_binders,
                body: Box::new(subst_term(body, &next_subst)),
            }
        }
        AstTerm::Let {
            name,
            ty,
            value,
            body,
        } => {
            let mut next = subst.clone();
            let _shadow = next.remove(name);
            AstTerm::Let {
                name: name.clone(),
                ty: ty.as_ref().map(|t| Box::new(subst_term(t, subst))),
                value: Box::new(subst_term(value, subst)),
                body: Box::new(subst_term(body, &next)),
            }
        }
        AstTerm::Match {
            scrutinee,
            has_as,
            ret,
            branches,
        } => subst_match(scrutinee, *has_as, ret, branches, subst),
        AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => term.clone(),
    }
}

fn subst_match(
    scrutinee: &AstTerm,
    has_as: bool,
    ret: &Option<Box<AstTerm>>,
    branches: &[crate::MatchBranch],
    subst: &BTreeMap<String, AstTerm>,
) -> AstTerm {
    AstTerm::Match {
        scrutinee: Box::new(subst_term(scrutinee, subst)),
        has_as,
        ret: ret.as_ref().map(|r| Box::new(subst_term(r, subst))),
        branches: branches
            .iter()
            .map(|br| {
                let mut next = subst.clone();
                for b in br.binders() {
                    let _shadow = next.remove(b);
                }
                crate::MatchBranch::new(
                    br.constructor().to_owned(),
                    br.binders().to_vec(),
                    subst_term(br.body(), &next),
                )
            })
            .collect(),
    }
}

fn subst_binders(
    binders: &[crate::Binder],
    subst: &BTreeMap<String, AstTerm>,
) -> (Vec<crate::Binder>, BTreeMap<String, AstTerm>) {
    let mut next = subst.clone();
    let mut out = Vec::with_capacity(binders.len());
    for b in binders {
        out.push(crate::Binder::new(
            b.name().to_owned(),
            subst_term(b.ty(), &next),
            b.implicit(),
        ));
        let _shadow = next.remove(b.name());
    }
    (out, next)
}

pub(super) fn is_ident(term: &AstTerm, qname: &str) -> bool {
    matches!(term, AstTerm::Ident(name) if name == qname)
}

pub(super) fn is_app_of(term: &AstTerm, qname: &str, arity: usize) -> bool {
    matches!(term, AstTerm::App { head, args, .. } if is_ident(head, qname) && args.len() == arity)
}

pub(super) fn as_bin<'a>(term: &'a AstTerm, qname: &str) -> Option<(&'a AstTerm, &'a AstTerm)> {
    if let AstTerm::App { head, args, .. } = term {
        if is_ident(head, qname) {
            if let [a, b] = args.as_slice() {
                return Some((a.term(), b.term()));
            }
        }
    }
    None
}

pub(super) fn as_cmp(term: &AstTerm) -> Option<(&str, &AstTerm, &AstTerm)> {
    if let Some((a, b)) = as_bin(term, Z_LE) {
        return Some((Z_LE, a, b));
    }
    if let Some((a, b)) = as_bin(term, Z_LT) {
        return Some((Z_LT, a, b));
    }
    None
}

pub(super) fn as_app1<'a>(term: &'a AstTerm, qname: &str) -> Option<&'a AstTerm> {
    if let AstTerm::App { head, args, .. } = term {
        if is_ident(head, qname) {
            return args.last().map(crate::Arg::term);
        }
    }
    None
}

pub(super) fn as_app2<'a>(term: &'a AstTerm, qname: &str) -> Option<(&'a AstTerm, &'a AstTerm)> {
    if let AstTerm::App { head, args, .. } = term {
        if is_ident(head, qname) {
            let n = args.len();
            if n >= 2 {
                return Some((args[n - 2].term(), args[n - 1].term()));
            }
        }
    }
    None
}

pub(super) fn as_eq_any(term: &AstTerm) -> Option<(&AstTerm, &AstTerm)> {
    if let AstTerm::App { head, args, .. } = term {
        if is_ident(head, LOGIC_EQ) && args.len() == 3 {
            return Some((args[1].term(), args[2].term()));
        }
    }
    None
}

pub(super) fn as_eq_const(
    term: &AstTerm,
    mode: TargetMode<'_>,
    env: &ConstEnv<'_>,
    owner: &str,
) -> Result<Option<(String, i64)>, RustGenError> {
    let Some((lhs, rhs)) = as_eq_any(term) else {
        return Ok(None);
    };
    let Some(target) = target_of(lhs, mode) else {
        return Ok(None);
    };
    let c = env.eval_int(owner, rhs)?;
    Ok(Some((target, c)))
}

pub(super) fn as_eq_bool(term: &AstTerm, self_var: &str, want: bool) -> Option<String> {
    let (lhs, rhs) = as_eq_any(term)?;
    if matches!(rhs, AstTerm::Bool(b) if *b == want) {
        return target_of(lhs, TargetMode::Record(self_var));
    }
    None
}

pub(super) fn as_short_proof_const(term: &AstTerm) -> Option<String> {
    match term {
        AstTerm::Ident(name) => name.strip_prefix(PROOF_PREFIX).map(str::to_owned),
        AstTerm::App { head, .. } => match head.as_ref() {
            AstTerm::Ident(name) => name.strip_prefix(PROOF_PREFIX).map(str::to_owned),
            AstTerm::Int(_)
            | AstTerm::BigInt(_)
            | AstTerm::Bool(_)
            | AstTerm::App { .. }
            | AstTerm::Fun { .. }
            | AstTerm::Forall { .. }
            | AstTerm::Let { .. }
            | AstTerm::Match { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => None,
        },
        AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => None,
    }
}

pub(super) fn as_in<'a>(term: &'a AstTerm, x: &str) -> Option<(&'a AstTerm, &'a AstTerm)> {
    if let AstTerm::App { head, args, .. } = term {
        if is_ident(head, LIST_IN)
            && args.len() == 3
            && matches!(args[1].term(), AstTerm::Ident(n) if n == x)
        {
            return Some((args[1].term(), args[2].term()));
        }
    }
    None
}

pub(super) fn as_is_table(term: &AstTerm) -> Option<(&AstTerm, &AstTerm, &AstTerm)> {
    if let AstTerm::App { head, args, .. } = term {
        if is_ident(head, IS_TABLE) && args.len() == 4 {
            return Some((args[1].term(), args[2].term(), args[3].term()));
        }
    }
    None
}

pub(super) fn as_set_mem_hyp(term: &AstTerm, x: &str, mode: TargetMode<'_>) -> Option<String> {
    let (lhs, rhs) = as_eq_any(term)?;
    if !matches!(rhs, AstTerm::Bool(true)) {
        return None;
    }
    let AstTerm::App { head, args, .. } = lhs else {
        return None;
    };
    let (target, rest) = match_applied_prefix(head, args, mode, x)?;
    rest.is_empty().then_some(target)
}

pub(super) fn eval_range_set(
    owner: &str,
    term: &AstTerm,
    env: &ConstEnv<'_>,
) -> Result<(i64, i64), RustGenError> {
    if let Some(n_term) = as_app1(term, MEMBERS) {
        let n = env.eval_int(owner, n_term)?;
        return Ok((0, n - 1));
    }
    if let Some((a, b)) = as_app2(term, ZR) {
        return Ok((env.eval_int(owner, a)?, env.eval_int(owner, b)?));
    }
    Err(RustGenError::at(
        owner,
        "SubsetOf requires `members n` or `zr lo hi`",
    ))
}

pub(super) fn target_of(term: &AstTerm, mode: TargetMode<'_>) -> Option<String> {
    match mode {
        TargetMode::Binders(names) => match term {
            AstTerm::Ident(name) if names.iter().any(|b| b == name) => Some(name.clone()),
            AstTerm::Ident(_)
            | AstTerm::Int(_)
            | AstTerm::BigInt(_)
            | AstTerm::Bool(_)
            | AstTerm::App { .. }
            | AstTerm::Fun { .. }
            | AstTerm::Forall { .. }
            | AstTerm::Let { .. }
            | AstTerm::Match { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => None,
        },
        TargetMode::Record(self_var) => {
            let AstTerm::App { head, args, .. } = term else {
                return None;
            };
            let AstTerm::Ident(qname) = head.as_ref() else {
                return None;
            };
            let field = qname.strip_prefix(PROOF_PREFIX)?;
            let arg = args.last()?;
            if matches!(arg.term(), AstTerm::Ident(n) if n == self_var) {
                Some(field.to_owned())
            } else {
                None
            }
        }
    }
}

/// Matches either `f idx_var [rest...]` (curried/binder mode) or `Proof.Spec.field [C] s idx_var [rest...]`.
pub(super) fn match_applied_prefix<'a>(
    head: &AstTerm,
    args: &'a [crate::Arg],
    mode: TargetMode<'_>,
    idx_var: &str,
) -> Option<(String, &'a [crate::Arg])> {
    if let Some((first, rest)) = args.split_first() {
        if matches!(first.term(), AstTerm::Ident(n) if n == idx_var) {
            if let Some(target) = target_of(head, mode) {
                return Some((target, rest));
            }
        }
    }
    if let TargetMode::Record(self_var) = mode {
        let AstTerm::Ident(qname) = head else {
            return None;
        };
        let field = qname.strip_prefix(PROOF_PREFIX)?;
        // `field s x [rest...]` or `field C s x [rest...]`.
        for pos in [0usize, 1usize] {
            if args.len() >= pos + 2
                && matches!(args[pos].term(), AstTerm::Ident(n) if n == self_var)
                && matches!(args[pos + 1].term(), AstTerm::Ident(n) if n == idx_var)
            {
                return Some((field.to_owned(), &args[pos + 2..]));
            }
        }
    }
    None
}
