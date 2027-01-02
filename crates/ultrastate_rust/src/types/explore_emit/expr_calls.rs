// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `Exec`/`Spec` call lowering, record projection, and type inference for cluster expressions.

use super::expr::{ClusterExprCtx, LocalTy, SPEC_PREFIX};
use super::{rust_ident, to_i64_expr};
use crate::{Arg, AstTerm, FieldDomain, PrintedDef, RustGenError};

impl ClusterExprCtx<'_> {
    pub(super) fn lower_exec_app(
        &self,
        place: &str,
        short: &str,
        args: &[Arg],
    ) -> Result<String, RustGenError> {
        if short == self.schema.nodes_x_field() && args.len() >= 2 {
            let sx = self.lower(place, args[args.len() - 2].term())?;
            let q = self.lower(place, args[args.len() - 1].term())?;
            return Ok(format!("node_at(&{sx}.nodes, {q})"));
        }
        if short == self.schema.net_x_field() && args.len() == 1 {
            let sx = self.lower(place, args[0].term())?;
            return Ok(format!("{sx}.net"));
        }
        for hist in self.schema.histories() {
            if short == hist.x_name() && !args.is_empty() {
                let sx = self.lower(place, args[0].term())?;
                let mut expr = format!("{sx}.{}", rust_ident(hist.name()));
                for (a, idx) in args[1..].iter().zip(hist.indices()) {
                    let k = self.lower(place, a.term())?;
                    expr = format!("{expr}[hist_idx({k}, {})]", idx.lo());
                }
                return Ok(expr);
            }
        }
        if let Some(PrintedDef::Definition { body, .. }) = self.cluster.exec_defs().get(short) {
            let _h = self.helpers_needed.borrow_mut().insert(short.to_owned());
            let call_args = self.lower_helper_call_args(place, body, args)?;
            return Ok(format!(
                "exec_{}({})",
                rust_ident(short),
                call_args.join(", ")
            ));
        }
        Err(RustGenError::at(
            place,
            format!("unmapped Exec call `Proof.Exec.{short}`"),
        ))
    }

    pub(super) fn lower_spec_app(
        &self,
        place: &str,
        short: &str,
        args: &[Arg],
    ) -> Result<String, RustGenError> {
        if let Some(v) = self.domains.const_ints().get(short) {
            return Ok(format!("{v}_i64"));
        }
        if let Some(b) = self.domains.const_bools().get(short) {
            return Ok(if *b { "true" } else { "false" }.to_owned());
        }
        if short == "node" && args.len() == 1 {
            return Ok(format!("{}.node()", self.lower(place, args[0].term())?));
        }
        if short.ends_with("_eqb") && args.len() == 2 {
            return Ok(format!(
                "(({}) == ({}))",
                self.lower(place, args[0].term())?,
                self.lower(place, args[1].term())?
            ));
        }
        if let Some(proj) = self.try_lower_record_proj(place, short, args)? {
            return Ok(proj);
        }
        if let Some(PrintedDef::Definition { body, .. }) = self.cluster.spec_defs().get(short) {
            let _h = self
                .helpers_needed
                .borrow_mut()
                .insert(format!("SPEC:{short}"));
            let call_args = self.lower_helper_call_args(place, body, args)?;
            return Ok(format!(
                "spec_{}({})",
                rust_ident(short),
                call_args.join(", ")
            ));
        }
        for (rname, def) in self.cluster.spec_defs().iter() {
            if let PrintedDef::Record(rec) = def {
                if rec.constructor() == short && args.len() == rec.fields().len() {
                    let mut inits = Vec::new();
                    for (f, a) in rec.fields().iter().zip(args) {
                        inits.push(format!(
                            "{}: {}",
                            rust_ident(f.name()),
                            self.lower(place, a.term())?
                        ));
                    }
                    return Ok(format!("{rname} {{ {} }}", inits.join(", ")));
                }
            }
        }
        Err(RustGenError::at(
            place,
            format!("unmapped Spec call `Proof.Spec.{short}`"),
        ))
    }

    fn lower_helper_call_args(
        &self,
        place: &str,
        body: &AstTerm,
        args: &[Arg],
    ) -> Result<Vec<String>, RustGenError> {
        let mut binders = Vec::new();
        let mut cur = body;
        while let AstTerm::Fun {
            binders: bs,
            body: inner,
        } = cur
        {
            binders.extend(bs.iter());
            cur = inner;
        }
        let skip_c = binders
            .first()
            .is_some_and(|b| matches!(b.ty(), AstTerm::Ident(t) if t == "Proof.Spec.Constants"));
        let param_binders: Vec<_> = if skip_c {
            binders.into_iter().skip(1).collect()
        } else {
            binders
        };
        let arg_slice = if skip_c && args.len() == param_binders.len() + 1 {
            &args[1..]
        } else {
            args
        };
        let mut out = Vec::with_capacity(arg_slice.len());
        for (i, a) in arg_slice.iter().enumerate() {
            let rendered = self.lower(place, a.term())?;
            let already_ref = matches!(
                a.term(),
                AstTerm::Ident(n)
                    if matches!(self.locals.get(n), Some((_, LocalTy::State | LocalTy::Seq)))
            );
            let needs_ref = param_binders.get(i).is_some_and(|b| {
                matches!(b.ty(), AstTerm::Ident(t) if t == "Proof.Exec.StateX" || t == "Proof.Spec.State")
                    || matches!(b.ty(), AstTerm::App { head, .. } if matches!(head.as_ref(), AstTerm::Ident(h) if h.ends_with("list")))
            });
            if needs_ref && !already_ref && !rendered.starts_with('&') {
                out.push(format!("&{rendered}"));
            } else {
                out.push(rendered);
            }
        }
        Ok(out)
    }

    fn try_lower_record_proj(
        &self,
        place: &str,
        short: &str,
        args: &[Arg],
    ) -> Result<Option<String>, RustGenError> {
        if args.is_empty() {
            return Ok(None);
        }
        let obj = self.lower(place, args[0].term())?;
        if let Some(node_fields) = self.domains.record_fields("Node") {
            if let Some((_, dom)) = node_fields.iter().find(|(k, _)| k == short) {
                let rf = self.domains.names().rust_field("Node", short);
                return Ok(Some(lower_dom_proj(
                    &obj,
                    &rf,
                    dom,
                    &args[1..],
                    self,
                    place,
                )?));
            }
        }
        for (rname, fields) in self.domains.all_records() {
            if rname == "Node" {
                continue;
            }
            if let Some((_, dom)) = fields.iter().find(|(k, _)| k == short) {
                if matches!(self.infer_ty(args[0].term()), LocalTy::Record(ref rn) if rn == rname) {
                    let rf = self.domains.names().rust_field(rname, short);
                    return Ok(Some(lower_dom_proj(
                        &obj,
                        &rf,
                        dom,
                        &args[1..],
                        self,
                        place,
                    )?));
                }
            }
        }
        for (_, def) in self.cluster.spec_defs().iter() {
            if let PrintedDef::Record(rec) = def {
                if rec.fields().iter().any(|f| f.name() == short)
                    && matches!(self.infer_ty(args[0].term()), LocalTy::Record(ref rn) if rn == rec.name())
                {
                    return Ok(Some(format!("{obj}.{}", rust_ident(short))));
                }
            }
        }
        Ok(None)
    }

    pub(super) fn infer_ty(&self, term: &AstTerm) -> LocalTy {
        match term {
            AstTerm::Int(_) => LocalTy::Int,
            AstTerm::Bool(_) => LocalTy::Bool,
            AstTerm::Ident(n) => self
                .locals
                .get(n)
                .map_or(LocalTy::Unknown, |(_, t)| t.clone()),
            AstTerm::App { head, args, .. } => {
                let AstTerm::Ident(h) = head.as_ref() else {
                    return LocalTy::Unknown;
                };
                if h == "Proof.Spec.node" || h == "Proof.Exec.nodesX" {
                    return LocalTy::Node;
                }
                if h == "Proof.Spec.Step" {
                    return LocalTy::NodeOut;
                }
                if let Some(short) = h.strip_prefix(SPEC_PREFIX) {
                    if let Some(node_fields) = self.domains.record_fields("Node") {
                        if let Some((_, dom)) = node_fields.iter().find(|(k, _)| k == short) {
                            return dom_to_local_ty(dom, args.len().saturating_sub(1));
                        }
                    }
                    if matches!(
                        self.cluster.spec_defs().get("Commitment"),
                        Some(PrintedDef::Record(_))
                    ) && short == "elt"
                    {
                        return LocalTy::Record("Commitment".to_owned());
                    }
                }
                if h == "UltraState.Sequences.elt" && args.len() >= 3 {
                    if let AstTerm::App { head: dh, .. } = args[args.len() - 3].term() {
                        if let AstTerm::Ident(dn) = dh.as_ref() {
                            if dn.ends_with("mkCommitment") {
                                return LocalTy::Record("Commitment".to_owned());
                            }
                        }
                    }
                    return LocalTy::Int;
                }
                LocalTy::Unknown
            }
            AstTerm::Let { body, .. } => self.infer_ty(body),
            AstTerm::BigInt(_)
            | AstTerm::Fun { .. }
            | AstTerm::Forall { .. }
            | AstTerm::Match { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => LocalTy::Unknown,
        }
    }
}

fn lower_dom_proj(
    obj: &str,
    rf: &str,
    dom: &FieldDomain,
    rest: &[Arg],
    ctx: &ClusterExprCtx<'_>,
    place: &str,
) -> Result<String, RustGenError> {
    match (dom, rest) {
        (FieldDomain::IntRange { .. }, []) => {
            Ok(to_i64_expr(&format!("{obj}.{rf}()"), dom, ctx.domains))
        }
        (FieldDomain::Fun { lo, hi, value }, [idx]) => {
            let k = ctx.lower(place, idx.term())?;
            let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(1).max(1);
            let elem = format!("{obj}.{rf}()[hist_idx({k}, {lo}).min({})]", len - 1);
            Ok(to_i64_expr(&elem, value, ctx.domains))
        }
        (FieldDomain::Set { lo, hi }, [idx]) => {
            let k = ctx.lower(place, idx.term())?;
            let w = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            Ok(format!("{obj}.{rf}().contains({lo}, {w}, {k})"))
        }
        (
            FieldDomain::Set2D {
                outer_lo,
                outer_hi,
                inner_lo,
                inner_hi,
            },
            [i, j],
        ) => {
            let ik = ctx.lower(place, i.term())?;
            let jk = ctx.lower(place, j.term())?;
            let olen = usize::try_from((outer_hi - outer_lo + 1).max(0))
                .unwrap_or(1)
                .max(1);
            let iw = usize::try_from((inner_hi - inner_lo + 1).max(0)).unwrap_or(0);
            Ok(format!(
                "{obj}.{rf}()[hist_idx({ik}, {outer_lo}).min({})].contains({inner_lo}, {iw}, {jk})",
                olen - 1
            ))
        }
        (_, []) => Ok(format!("{obj}.{rf}()")),
        _ => Err(RustGenError::at(
            place,
            format!("unexpected args on projection `{rf}`"),
        )),
    }
}

fn dom_to_local_ty(dom: &FieldDomain, applied: usize) -> LocalTy {
    match dom {
        FieldDomain::IntRange { .. } => LocalTy::Int,
        FieldDomain::Bool => LocalTy::Bool,
        FieldDomain::Enum(e) => LocalTy::Enum(e.clone()),
        FieldDomain::Record(r) | FieldDomain::OptRecord { record: r, .. } => {
            LocalTy::Record(r.clone())
        }
        FieldDomain::Fun { value, .. } if applied >= 1 => dom_to_local_ty(value, applied - 1),
        FieldDomain::Fun { lo, hi, value } => {
            LocalTy::Fun(*lo, *hi, Box::new(dom_to_local_ty(value, 0)))
        }
        FieldDomain::Set { lo, hi } => LocalTy::Set(*lo, *hi),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => LocalTy::Set2D(*outer_lo, *outer_hi, *inner_lo, *inner_hi),
        FieldDomain::Seq { .. } | FieldDomain::Table { .. } => LocalTy::Seq,
        FieldDomain::Inductive(_) => LocalTy::Unknown,
    }
}
