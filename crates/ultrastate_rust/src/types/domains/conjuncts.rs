// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Parser for the 10 domain conjunct forms of `rocq/README.md`.

use std::collections::BTreeMap;

use super::conjunct_forall::absorb_forall;
use super::conjunct_match::{
    as_app1, as_app2, as_bin, as_cmp, as_eq_any, as_eq_bool, as_eq_const, as_is_table,
    as_short_proof_const, eval_range_set, flatten_and, is_app_of, is_ident, target_of, unfold_pred,
    LOGIC_AND, LOGIC_FALSE, LOGIC_OR, LOGIC_TRUE, MEMBER, PROOF_PREFIX, SEQ_LEN, SUBSET_OF, Z_LT,
};
use super::eval::ConstEnv;
use super::FieldDomain;
use crate::{AstTerm, PrintedDef, PrintedSpec, RustGenError};

pub(super) use super::conjunct_match::{as_eq_bool as match_eq_bool, TargetMode};

/// Partial facts accumulated for one field across separate conjuncts (e.g. `len` + `In`).
#[derive(Default)]
pub(super) struct FieldAcc {
    lo: Option<i64>,
    hi: Option<i64>,
    extra: Option<i64>,
    len_max: Option<usize>,
    table_bounds: Option<(i64, i64)>,
    elem: Option<FieldDomain>,
    direct: Option<FieldDomain>,
    two_bounds: bool,
}

impl FieldAcc {
    pub(super) fn set_direct(&mut self, domain: FieldDomain) {
        if self.direct.is_some()
            || self.lo.is_some()
            || self.hi.is_some()
            || self.len_max.is_some()
            || self.table_bounds.is_some()
        {
            self.two_bounds = true;
        }
        self.direct = Some(domain);
    }

    pub(super) fn set_elem(&mut self, elem: FieldDomain) {
        if self.elem.is_some() {
            self.two_bounds = true;
        }
        self.elem = Some(elem);
    }

    fn set_lo(&mut self, lo: i64) {
        if self.lo.is_some()
            || self.direct.is_some()
            || self.len_max.is_some()
            || self.table_bounds.is_some()
        {
            self.two_bounds = true;
        }
        self.lo = Some(lo);
    }

    fn set_hi(&mut self, hi: i64) {
        if self.hi.is_some()
            || self.direct.is_some()
            || self.len_max.is_some()
            || self.table_bounds.is_some()
        {
            self.two_bounds = true;
        }
        self.hi = Some(hi);
    }

    fn set_extra(&mut self, extra: i64) {
        if self.extra.is_some() {
            self.two_bounds = true;
        }
        self.extra = Some(extra);
    }

    fn set_len_max(&mut self, max_len: usize) {
        if self.len_max.is_some()
            || self.table_bounds.is_some()
            || self.direct.is_some()
            || self.lo.is_some()
            || self.hi.is_some()
        {
            self.two_bounds = true;
        }
        self.len_max = Some(max_len);
    }

    fn set_table_bounds(&mut self, lo: i64, hi: i64) {
        if self.table_bounds.is_some()
            || self.len_max.is_some()
            || self.direct.is_some()
            || self.lo.is_some()
            || self.hi.is_some()
        {
            self.two_bounds = true;
        }
        self.table_bounds = Some((lo, hi));
    }

    fn finish(
        self,
        owner: &str,
        field: &str,
        elem_hint: Option<&FieldDomain>,
    ) -> Result<Option<FieldDomain>, RustGenError> {
        if self.two_bounds {
            return Err(RustGenError::at(
                owner,
                format!("`{field}` of {owner} has two domains"),
            ));
        }
        if let Some(d) = self.direct {
            if self.extra.is_some() {
                return Err(RustGenError::at(
                    owner,
                    format!("`{field}` of {owner} cannot take a sentinel value"),
                ));
            }
            return Ok(Some(d));
        }
        if let Some(max_len) = self.len_max {
            let elem = self.elem.or_else(|| elem_hint.cloned()).ok_or_else(|| {
                RustGenError::at(owner, format!("`{field}` has no element domain"))
            })?;
            return Ok(Some(FieldDomain::Seq {
                max_len,
                elem: Box::new(elem),
            }));
        }
        if let Some((lo, hi)) = self.table_bounds {
            let elem = self.elem.or_else(|| elem_hint.cloned()).ok_or_else(|| {
                RustGenError::at(owner, format!("`{field}` has no element domain"))
            })?;
            return Ok(Some(FieldDomain::Table {
                lo,
                hi,
                elem: Box::new(elem),
            }));
        }
        if let (Some(lo), Some(hi)) = (self.lo, self.hi) {
            return Ok(Some(FieldDomain::IntRange {
                lo,
                hi,
                extra: self.extra,
            }));
        }
        if self.lo.is_some() || self.hi.is_some() || self.extra.is_some() {
            return Err(RustGenError::at(
                owner,
                format!("the field `{field}` has an incomplete integer bound"),
            ));
        }
        Ok(None)
    }
}

pub(super) fn parse_predicate_fields(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    body: &AstTerm,
    elem_hints: &BTreeMap<String, FieldDomain>,
) -> Result<BTreeMap<String, FieldDomain>, RustGenError> {
    let mut parts = Vec::new();
    flatten_and(body, &mut parts);
    if let Some(self_var) = mode.single_self() {
        if let Some((flag, absent_const)) = detect_opt_record(parts.as_slice(), &self_var) {
            let mut out = BTreeMap::new();
            let _prev = out.insert(
                "__opt_record__".to_owned(),
                FieldDomain::OptRecord {
                    flag,
                    record: owner.to_owned(),
                    absent_const,
                },
            );
            return Ok(out);
        }
    }
    let part_count = parts.len();
    let mut accs: BTreeMap<String, FieldAcc> = BTreeMap::new();
    for part in parts {
        let unfolded = unfold_pred(spec, part, 0);
        if is_ident(&unfolded, LOGIC_TRUE) {
            continue;
        }
        if is_ident(&unfolded, LOGIC_FALSE) {
            if part_count != 1 {
                return Err(RustGenError::at(
                    owner,
                    "`False` cannot be combined with other conjuncts",
                ));
            }
            let mut out = BTreeMap::new();
            let _prev = out.insert("__false__".to_owned(), FieldDomain::Bool);
            return Ok(out);
        }
        let mut sub = Vec::new();
        flatten_and(&unfolded, &mut sub);
        for item in sub {
            absorb_conjunct(spec, env, owner, mode, item, &mut accs)?;
        }
    }
    let mut result = BTreeMap::new();
    for (field, acc) in accs {
        let hint = elem_hints.get(&field);
        if let Some(domain) = acc.finish(owner, &field, hint)? {
            let _prev = result.insert(field, domain);
        }
    }
    Ok(result)
}

fn absorb_conjunct(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    term: &AstTerm,
    accs: &mut BTreeMap<String, FieldAcc>,
) -> Result<(), RustGenError> {
    let term = unfold_pred(spec, term, 0);
    if is_ident(&term, LOGIC_TRUE) {
        return Ok(());
    }
    if is_app_of(&term, LOGIC_AND, 2) {
        let mut sub = Vec::new();
        flatten_and(&term, &mut sub);
        for item in sub {
            absorb_conjunct(spec, env, owner, mode, item, accs)?;
        }
        return Ok(());
    }
    if try_absorb_scalar(spec, env, owner, mode, &term, accs)? {
        return Ok(());
    }
    if try_absorb_collection(env, owner, mode, &term, accs)? {
        return Ok(());
    }
    if let AstTerm::Forall { binders, body } = &term {
        if absorb_forall(spec, env, owner, mode, binders, body, accs)? {
            return Ok(());
        }
    }
    if try_absorb_nested_ok(spec, owner, mode, &term, accs)? {
        return Ok(());
    }
    Err(RustGenError::at(
        owner,
        format!("the conjunct `{term:?}` has no rule"),
    ))
}

fn try_absorb_scalar(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    term: &AstTerm,
    accs: &mut BTreeMap<String, FieldAcc>,
) -> Result<bool, RustGenError> {
    if let Some((lhs, rhs)) = as_bin(term, LOGIC_OR) {
        if let Some((target, c)) = as_eq_const(rhs, mode, env, owner)? {
            let mut local = BTreeMap::new();
            absorb_conjunct(spec, env, owner, mode, lhs, &mut local)?;
            if local.len() != 1 || !local.contains_key(&target) {
                return Err(RustGenError::at(
                    owner,
                    format!("disjunction sentinel for `{target}` does not match left branch"),
                ));
            }
            absorb_conjunct(spec, env, owner, mode, lhs, accs)?;
            accs.entry(target).or_default().set_extra(c);
            return Ok(true);
        }
        if let Some((target, c)) = as_eq_const(lhs, mode, env, owner)? {
            let mut local = BTreeMap::new();
            absorb_conjunct(spec, env, owner, mode, rhs, &mut local)?;
            if local.len() != 1 || !local.contains_key(&target) {
                return Err(RustGenError::at(
                    owner,
                    format!("disjunction sentinel for `{target}` does not match right branch"),
                ));
            }
            absorb_conjunct(spec, env, owner, mode, rhs, accs)?;
            accs.entry(target).or_default().set_extra(c);
            return Ok(true);
        }
    }
    if let Some((op, a, b)) = as_cmp(term) {
        if let Some(target) = target_of(b, mode) {
            let n = env.eval_int(owner, a)?;
            let lo = if op == Z_LT { n + 1 } else { n };
            accs.entry(target).or_default().set_lo(lo);
            return Ok(true);
        }
        if let Some(target) = target_of(a, mode) {
            let n = env.eval_int(owner, b)?;
            let hi = if op == Z_LT { n - 1 } else { n };
            accs.entry(target).or_default().set_hi(hi);
            return Ok(true);
        }
    }
    if let Some((n_term, f_term)) = as_app2(term, MEMBER) {
        if let Some(target) = target_of(f_term, mode) {
            let n = env.eval_int(owner, n_term)?;
            let entry = accs.entry(target).or_default();
            entry.set_lo(0);
            entry.set_hi(n - 1);
            return Ok(true);
        }
    }
    Ok(false)
}

fn try_absorb_collection(
    env: &ConstEnv<'_>,
    owner: &str,
    mode: TargetMode<'_>,
    term: &AstTerm,
    accs: &mut BTreeMap<String, FieldAcc>,
) -> Result<bool, RustGenError> {
    if let Some((set_term, f_term)) = as_app2(term, SUBSET_OF) {
        if let Some(target) = target_of(f_term, mode) {
            let (lo, hi) = eval_range_set(owner, set_term, env)?;
            accs.entry(target)
                .or_default()
                .set_direct(FieldDomain::Set { lo, hi });
            return Ok(true);
        }
    }
    if let Some((lhs, rhs)) = as_bin(term, super::conjunct_match::Z_LE) {
        if let Some(len_arg) = as_app1(lhs, SEQ_LEN) {
            if let Some(target) = target_of(len_arg, mode) {
                let max_len = usize::try_from(env.eval_int(owner, rhs)?).map_err(|_| {
                    RustGenError::at(owner, format!("negative sequence bound on `{target}`"))
                })?;
                accs.entry(target).or_default().set_len_max(max_len);
                return Ok(true);
            }
        }
    }
    if let Some((lo_t, hi_t, l_t)) = as_is_table(term) {
        if let Some(target) = target_of(l_t, mode) {
            let lo = env.eval_int(owner, lo_t)?;
            let hi = env.eval_int(owner, hi_t)?;
            accs.entry(target).or_default().set_table_bounds(lo, hi);
            return Ok(true);
        }
    }
    Ok(false)
}

fn try_absorb_nested_ok(
    spec: &PrintedSpec,
    owner: &str,
    mode: TargetMode<'_>,
    term: &AstTerm,
    accs: &mut BTreeMap<String, FieldAcc>,
) -> Result<bool, RustGenError> {
    let AstTerm::App { head, args, .. } = term else {
        return Ok(false);
    };
    let AstTerm::Ident(qname) = head.as_ref() else {
        return Ok(false);
    };
    let Some(type_name) = qname
        .strip_prefix(PROOF_PREFIX)
        .and_then(|s| s.strip_suffix("OK"))
    else {
        return Ok(false);
    };
    let Some(arg) = args.last() else {
        return Ok(false);
    };
    let Some(target) = target_of(arg.term(), mode) else {
        return Ok(false);
    };
    let dom = match spec.get(type_name) {
        Some(PrintedDef::Record(_)) => FieldDomain::Record(type_name.to_owned()),
        Some(PrintedDef::Inductive(_)) => FieldDomain::Inductive(type_name.to_owned()),
        _ => {
            return Err(RustGenError::at(
                owner,
                format!("the conjunct `{qname}` has no rule"),
            ));
        }
    };
    accs.entry(target).or_default().set_direct(dom);
    Ok(true)
}

fn detect_opt_record(parts: &[&AstTerm], self_var: &str) -> Option<(String, String)> {
    if parts.len() != 2 {
        return None;
    }
    for (pos_idx, neg_idx) in [(0, 1), (1, 0)] {
        let AstTerm::Forall {
            binders: neg_b,
            body: neg_c,
        } = parts[neg_idx]
        else {
            continue;
        };
        let [nb] = neg_b.as_slice() else {
            continue;
        };
        let Some(flag) = as_eq_bool(nb.ty(), self_var, false) else {
            continue;
        };
        let AstTerm::Forall { binders: pos_b, .. } = parts[pos_idx] else {
            continue;
        };
        let [pb] = pos_b.as_slice() else {
            continue;
        };
        if as_eq_bool(pb.ty(), self_var, true).as_deref() != Some(flag.as_str()) {
            continue;
        }
        if let Some((lhs, rhs)) = as_eq_any(neg_c) {
            if matches!(lhs, AstTerm::Ident(n) if n == self_var) {
                if let Some(c) = as_short_proof_const(rhs) {
                    return Some((flag, c));
                }
            }
        }
    }
    None
}
