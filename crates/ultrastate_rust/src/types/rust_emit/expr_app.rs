// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Lowers record/inductive constructors, projections, and helper calls.

use super::expr::LowerCtx;
use super::expr_kind::{
    find_payload_ctor, format_i64, helper_fn_name, maybe_narrow, ValKind, PROOF_PREFIX,
};
use crate::{Arg, AstTerm, FieldDomain, PrintedDef, RustGenError};

impl LowerCtx<'_> {
    pub(super) fn lower_app(
        &self,
        place: &str,
        head: &AstTerm,
        args: &[Arg],
    ) -> Result<String, RustGenError> {
        let AstTerm::Ident(qname) = head else {
            return Err(RustGenError::at(
                place,
                "cannot lower non-ident application",
            ));
        };
        if let Some(expr) = self.try_lower_builtin(place, qname, args)? {
            return Ok(expr);
        }
        if args.len() == 1 {
            if let Some((local, ValKind::Domain(FieldDomain::Set { lo, hi }))) =
                self.locals.get(qname)
            {
                let k = self
                    .with_expected(Some(ValKind::Int))
                    .lower(place, args[0].term())?;
                let w = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
                return Ok(format!("{local}.contains({lo}, {w}, {k})"));
            }
        }
        let Some(short) = qname.strip_prefix(PROOF_PREFIX) else {
            return Err(RustGenError::at(
                place,
                format!("cannot lower unmapped call `{qname}`"),
            ));
        };
        if let Some(val) = self.domains.const_ints().get(short) {
            return Ok(format_i64(*val));
        }
        if let Some(b) = self.domains.const_bools().get(short) {
            return Ok(if *b { "true" } else { "false" }.to_owned());
        }
        if short.ends_with("_eqb") && args.len() == 2 {
            let a = self.with_expected(None).lower(place, args[0].term())?;
            let b = self.with_expected(None).lower(place, args[1].term())?;
            return Ok(format!("(({a}) == ({b}))"));
        }
        if short == self.shape.node_out_ctor() {
            return self.lower_node_out(place, args);
        }
        if short == self.shape.node().constructor() {
            return self.lower_node_ctor(place, args);
        }
        if let Some((rec_name, fields)) = self.find_record_by_ctor(short) {
            return self.lower_record_ctor(place, rec_name, fields, args);
        }
        if let Some((ind, ctor)) = find_payload_ctor(self.shape, self.domains, short) {
            return self.lower_inductive_ctor(place, ind, ctor, args);
        }
        if let Some(proj) = self.try_lower_projection(place, short, args)? {
            return Ok(proj);
        }
        if let Some(PrintedDef::Definition { body, .. }) = self.spec.get(short) {
            return self.lower_helper_call(place, short, body, args);
        }
        Err(RustGenError::at(
            place,
            format!("cannot lower spec application `{qname}`"),
        ))
    }

    fn lower_record_ctor(
        &self,
        place: &str,
        rec_name: &str,
        fields: &[(String, FieldDomain)],
        args: &[Arg],
    ) -> Result<String, RustGenError> {
        if args.len() != fields.len() {
            return Err(RustGenError::at(
                place,
                format!("wrong arity for `{rec_name}`"),
            ));
        }
        let mut inits = Vec::with_capacity(fields.len());
        for ((fname, fdom), arg) in fields.iter().zip(args) {
            let rf = self.domains.names().rust_field(rec_name, fname);
            let val_e = self
                .with_expected(Some(ValKind::Domain(fdom.clone())))
                .lower(place, arg.term())?;
            inits.push(format!("{rf}: {}", maybe_narrow(&val_e, fdom)));
        }
        Ok(format!("{rec_name} {{ {} }}", inits.join(", ")))
    }

    fn lower_inductive_ctor(
        &self,
        place: &str,
        ind: &str,
        ctor: &str,
        args: &[Arg],
    ) -> Result<String, RustGenError> {
        let rv = self.domains.names().rust_variant(ind, ctor);
        if args.is_empty() {
            return Ok(format!("{ind}({ind}Case::{rv})"));
        }
        let param_doms = if ind == "Event" {
            self.domains.event_args(ctor)
        } else {
            self.domains
                .all_inductives()
                .get(ind)
                .and_then(|vs| vs.iter().find(|(vn, _)| vn == ctor))
                .map(|(_, ps)| ps.as_slice())
        }
        .ok_or_else(|| RustGenError::at(place, format!("missing args for `{ctor}`")))?;
        let mut inits = Vec::with_capacity(args.len());
        for ((pname, pdom), arg) in param_doms.iter().zip(args) {
            let ra = self.domains.names().rust_variant_arg(ind, ctor, pname);
            let val_e = self
                .with_expected(Some(ValKind::Domain(pdom.clone())))
                .lower(place, arg.term())?;
            inits.push(format!("{ra}: {}", maybe_narrow(&val_e, pdom)));
        }
        Ok(format!("{ind}({ind}Case::{rv} {{ {} }})", inits.join(", ")))
    }

    fn try_lower_projection(
        &self,
        place: &str,
        field_rocq: &str,
        args: &[Arg],
    ) -> Result<Option<String>, RustGenError> {
        for pos in [0usize, 1usize] {
            if args.len() <= pos {
                continue;
            }
            let obj_term = args[pos].term();
            let rec_name = match self.infer_kind(obj_term) {
                ValKind::Node => "Node".to_owned(),
                ValKind::Domain(FieldDomain::Record(n)) => n,
                ValKind::Int
                | ValKind::Bool
                | ValKind::NodeOut
                | ValKind::Unknown
                | ValKind::Domain(_) => continue,
            };
            let Some((_, fdom)) = self
                .domains
                .record_fields(&rec_name)
                .and_then(|fs| fs.iter().find(|(k, _)| k == field_rocq))
            else {
                continue;
            };
            let obj = self.with_expected(None).lower(place, obj_term)?;
            let rf = self.domains.names().rust_field(&rec_name, field_rocq);
            return self.lower_field_rest(place, &obj, &rf, field_rocq, fdom, &args[pos + 1..]);
        }
        Ok(None)
    }

    fn lower_field_rest(
        &self,
        place: &str,
        obj: &str,
        rf: &str,
        field_rocq: &str,
        fdom: &FieldDomain,
        rest: &[Arg],
    ) -> Result<Option<String>, RustGenError> {
        if rest.is_empty() {
            let expr = format!("{obj}.{rf}");
            return Ok(Some(if matches!(fdom, FieldDomain::IntRange { .. }) {
                format!("i64::from({expr})")
            } else {
                expr
            }));
        }
        if rest.len() == 1 {
            return self
                .lower_field_idx1(place, obj, rf, field_rocq, fdom, rest[0].term())
                .map(Some);
        }
        if rest.len() == 2 {
            if let FieldDomain::Set2D {
                outer_lo,
                outer_hi,
                inner_lo,
                inner_hi,
            } = fdom
            {
                let i = self
                    .with_expected(Some(ValKind::Int))
                    .lower(place, rest[0].term())?;
                let j = self
                    .with_expected(Some(ValKind::Int))
                    .lower(place, rest[1].term())?;
                let olen = usize::try_from((outer_hi - outer_lo + 1).max(0)).unwrap_or(0);
                if olen == 0 {
                    return Err(RustGenError::at(
                        place,
                        format!("empty Set2D outer domain on `{field_rocq}`"),
                    ));
                }
                let iw = usize::try_from((inner_hi - inner_lo + 1).max(0)).unwrap_or(0);
                return Ok(Some(format!(
                    "{obj}.{rf}[({i}).checked_sub({outer_lo}).and_then(|d| usize::try_from(d).ok()).unwrap_or(0).min({})].contains({inner_lo}, {iw}, {j})",
                    olen - 1
                )));
            }
        }
        Ok(None)
    }

    fn lower_field_idx1(
        &self,
        place: &str,
        obj: &str,
        rf: &str,
        field_rocq: &str,
        fdom: &FieldDomain,
        idx_term: &AstTerm,
    ) -> Result<String, RustGenError> {
        let k = self
            .with_expected(Some(ValKind::Int))
            .lower(place, idx_term)?;
        match fdom {
            FieldDomain::Fun { lo, hi, value } => {
                let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
                if len == 0 {
                    return Err(RustGenError::at(
                        place,
                        format!("empty function domain on `{field_rocq}`"),
                    ));
                }
                let raw = format!(
                    "{obj}.{rf}[({k}).checked_sub({lo}).and_then(|d| usize::try_from(d).ok()).unwrap_or(0).min({})]",
                    len - 1
                );
                Ok(if matches!(value.as_ref(), FieldDomain::IntRange { .. }) {
                    format!("i64::from({raw})")
                } else {
                    raw
                })
            }
            FieldDomain::Set { lo, hi } => {
                let w = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
                Ok(format!("{obj}.{rf}.contains({lo}, {w}, {k})"))
            }
            FieldDomain::Set2D {
                outer_lo, outer_hi, ..
            } => {
                let len = usize::try_from((outer_hi - outer_lo + 1).max(0)).unwrap_or(0);
                if len == 0 {
                    return Err(RustGenError::at(
                        place,
                        format!("empty Set2D outer domain on `{field_rocq}`"),
                    ));
                }
                Ok(format!(
                    "{obj}.{rf}[({k}).checked_sub({outer_lo}).and_then(|d| usize::try_from(d).ok()).unwrap_or(0).min({})]",
                    len - 1
                ))
            }
            FieldDomain::IntRange { .. }
            | FieldDomain::Bool
            | FieldDomain::Enum(_)
            | FieldDomain::Record(_)
            | FieldDomain::Inductive(_)
            | FieldDomain::Seq { .. }
            | FieldDomain::Table { .. }
            | FieldDomain::OptRecord { .. } => Err(RustGenError::at(
                place,
                format!("unexpected index on `{field_rocq}`"),
            )),
        }
    }

    fn lower_helper_call(
        &self,
        place: &str,
        short: &str,
        body: &AstTerm,
        args: &[Arg],
    ) -> Result<String, RustGenError> {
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
        let skip_const = args.len() == binders.len()
            && binders.first().is_some_and(
                |b| matches!(b.ty(), AstTerm::Ident(t) if t == "Proof.Spec.Constants"),
            );
        let mut lowered = Vec::new();
        for (idx, a) in args.iter().enumerate() {
            if idx == 0 && skip_const {
                continue;
            }
            let exp = binders
                .get(idx)
                .map(|b| ValKind::from_ast_ty(b.ty(), self.domains));
            lowered.push(self.with_expected(exp).lower(place, a.term())?);
        }
        Ok(format!("{}({})", helper_fn_name(short), lowered.join(", ")))
    }

    fn find_record_by_ctor(&self, ctor: &str) -> Option<(&str, &[(String, FieldDomain)])> {
        for (name, def) in self.spec.iter() {
            if let PrintedDef::Record(rec) = def {
                if rec.constructor() == ctor {
                    return self.domains.record_fields(name).map(|fs| (name, fs));
                }
            }
        }
        None
    }
}
