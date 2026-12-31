// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Lowers `NodeOut`, `Node` constructors, and in-place `let mut r = s` / `at_mut` updates.

use std::collections::BTreeMap;

use super::expr::LowerCtx;
use super::expr_kind::{maybe_narrow, safe_local_name, ValKind, PROOF_PREFIX};
use crate::{Arg, AstTerm, FieldDomain, RustGenError};

impl LowerCtx<'_> {
    pub(super) fn lower_node_out(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let [node_a, out_a] = args else {
            return Err(RustGenError::at(place, "malformed `NodeOut`"));
        };
        let node = self
            .with_expected(Some(ValKind::Node))
            .lower(place, node_a.term())?;
        let out_e = self
            .with_expected(Some(ValKind::NodeOut))
            .lower(place, out_a.term())?;
        Ok(format!("NodeOut {{ node: {node}, out: {out_e} }}"))
    }

    pub(super) fn lower_node_ctor(
        &self,
        place: &str,
        args: &[Arg],
    ) -> Result<String, RustGenError> {
        let fields = self
            .domains
            .record_fields("Node")
            .ok_or_else(|| RustGenError::at("Node", "missing Node fields"))?;
        if args.len() != fields.len() {
            return Err(RustGenError::at(place, "wrong arity for Node constructor"));
        }
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for ((fname, _), arg) in fields.iter().zip(args) {
            if let Some(base) = unchanged_or_upd_base(arg.term(), fname) {
                *counts.entry(base).or_default() += 1;
            }
        }
        let base_var = counts
            .into_iter()
            .max_by_key(|(_, c)| *c)
            .map(|(name, _)| name)
            .filter(|name| matches!(self.locals.get(name), Some((_, ValKind::Node))))
            .or_else(|| {
                let param = self.shape.step_node_param();
                matches!(self.locals.get(param), Some((_, ValKind::Node))).then(|| param.to_owned())
            });
        if let Some(base_rocq) = base_var {
            return self.lower_node_update(place, fields, args, &base_rocq);
        }
        let mut inits = Vec::with_capacity(fields.len());
        for ((fname, fdom), arg) in fields.iter().zip(args) {
            let rf = self.domains.names().rust_field("Node", fname);
            let val_e = self
                .with_expected(Some(ValKind::Domain(fdom.clone())))
                .lower(place, arg.term())?;
            inits.push(format!("{rf}: {}", maybe_narrow(&val_e, fdom)));
        }
        Ok(format!("Node {{ {} }}", inits.join(", ")))
    }

    fn lower_node_update(
        &self,
        place: &str,
        fields: &[(String, FieldDomain)],
        args: &[Arg],
        base_rocq: &str,
    ) -> Result<String, RustGenError> {
        let base_rust = self
            .locals
            .get(base_rocq)
            .map(|(r, _)| r.clone())
            .unwrap_or_else(|| safe_local_name(base_rocq));
        let mut prep = Vec::new();
        let mut assigns = Vec::new();
        let mut upds = Vec::new();
        for ((fname, fdom), arg) in fields.iter().zip(args) {
            let rf = self.domains.names().rust_field("Node", fname);
            if is_unchanged_proj(arg.term(), fname, base_rocq) {
                continue;
            }
            if let Some((k_term, v_term)) = as_upd_of(arg.term(), fname, base_rocq) {
                let (lo, val_dom) = upd_target_domain(place, fname, fdom)?;
                let k_e = self
                    .with_expected(Some(ValKind::Int))
                    .lower(place, k_term)?;
                let v_e = self
                    .with_expected(Some(ValKind::Domain(val_dom.clone())))
                    .lower(place, v_term)?;
                let idx_var = format!("u_k_{rf}");
                let val_var = format!("u_v_{rf}");
                prep.push(format!("let {idx_var} = ({k_e}) - {lo};"));
                prep.push(format!("let {val_var} = {};", maybe_narrow(&v_e, &val_dom)));
                upds.push(format!(
                    "if let Some(slot) = at_mut(&mut r.{rf}, {idx_var}) {{ *slot = {val_var}; }}"
                ));
                continue;
            }
            let val_e = self
                .with_expected(Some(ValKind::Domain(fdom.clone())))
                .lower(place, arg.term())?;
            let tmp = format!("f_{rf}");
            prep.push(format!("let {tmp} = {};", maybe_narrow(&val_e, fdom)));
            assigns.push(format!("r.{rf} = {tmp};"));
        }
        if prep.is_empty() {
            return Ok(base_rust);
        }
        let mut stmts = prep;
        stmts.push(format!("let mut r = {base_rust};"));
        stmts.extend(assigns);
        stmts.extend(upds);
        stmts.push("r".to_owned());
        Ok(format!("{{\n{}\n}}", stmts.join("\n")))
    }
}

fn upd_target_domain(
    place: &str,
    fname: &str,
    fdom: &FieldDomain,
) -> Result<(i64, FieldDomain), RustGenError> {
    match fdom {
        FieldDomain::Fun { lo, value, .. } => Ok((*lo, value.as_ref().clone())),
        FieldDomain::Set2D {
            outer_lo,
            inner_lo,
            inner_hi,
            ..
        } => Ok((
            *outer_lo,
            FieldDomain::Set {
                lo: *inner_lo,
                hi: *inner_hi,
            },
        )),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::Inductive(_)
        | FieldDomain::Set { .. }
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. }
        | FieldDomain::OptRecord { .. } => Err(RustGenError::at(
            place,
            format!("`upd` on non-function field `{fname}`"),
        )),
    }
}

fn is_unchanged_proj(term: &AstTerm, field: &str, base: &str) -> bool {
    let AstTerm::App { head, args, .. } = term else {
        return false;
    };
    let AstTerm::Ident(qname) = head.as_ref() else {
        return false;
    };
    qname.strip_prefix(PROOF_PREFIX) == Some(field)
        && args
            .last()
            .is_some_and(|a| matches!(a.term(), AstTerm::Ident(n) if n == base))
}

fn as_upd_of<'a>(term: &'a AstTerm, field: &str, base: &str) -> Option<(&'a AstTerm, &'a AstTerm)> {
    let AstTerm::App { head, args, .. } = term else {
        return None;
    };
    if !matches!(head.as_ref(), AstTerm::Ident(n) if n == "UltraState.Update.upd") {
        return None;
    }
    if args.len() < 3 {
        return None;
    }
    let n = args.len();
    is_unchanged_proj(args[n - 3].term(), field, base)
        .then(|| (args[n - 2].term(), args[n - 1].term()))
}

fn unchanged_or_upd_base(term: &AstTerm, field: &str) -> Option<String> {
    if let AstTerm::App { head, args, .. } = term {
        if let AstTerm::Ident(qname) = head.as_ref() {
            if qname.strip_prefix(PROOF_PREFIX) == Some(field) {
                if let Some(AstTerm::Ident(name)) = args.last().map(Arg::term) {
                    return Some(name.clone());
                }
            }
            if qname == "UltraState.Update.upd" && args.len() >= 3 {
                return unchanged_or_upd_base(args[args.len() - 3].term(), field);
            }
        }
    }
    None
}
