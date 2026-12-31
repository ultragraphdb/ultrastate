// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Lowers Gallina value expressions and helper bodies into `no_std` Rust expressions.

use std::collections::BTreeMap;

use super::expr_kind::{
    find_enum_ctor, find_payload_ctor, format_i64, helper_fn_name, is_const_false, maybe_narrow,
    safe_local_name, ValKind, PROOF_PREFIX,
};
use super::{fill_expr_for, rust_type_for, seq_struct_name};
use crate::{AstTerm, CoreDomains, CoreShape, FieldDomain, PrintedDef, PrintedSpec, RustGenError};

pub(super) struct LowerCtx<'a> {
    pub(super) spec: &'a PrintedSpec,
    pub(super) shape: &'a CoreShape,
    pub(super) domains: &'a CoreDomains,
    pub(super) locals: BTreeMap<String, (String, ValKind)>,
    pub(super) expected: Option<ValKind>,
}

impl<'a> LowerCtx<'a> {
    pub(super) fn new(
        spec: &'a PrintedSpec,
        shape: &'a CoreShape,
        domains: &'a CoreDomains,
    ) -> Self {
        Self {
            spec,
            shape,
            domains,
            locals: BTreeMap::new(),
            expected: None,
        }
    }

    pub(super) fn with_expected(&self, expected: Option<ValKind>) -> Self {
        Self {
            spec: self.spec,
            shape: self.shape,
            domains: self.domains,
            locals: self.locals.clone(),
            expected,
        }
    }

    pub(super) fn with_local(&self, rocq: &str, rust: String, kind: ValKind) -> Self {
        let mut locals = self.locals.clone();
        let _prev = locals.insert(rocq.to_owned(), (rust, kind));
        Self {
            spec: self.spec,
            shape: self.shape,
            domains: self.domains,
            locals,
            expected: self.expected.clone(),
        }
    }

    pub(super) fn lower(&self, place: &str, term: &AstTerm) -> Result<String, RustGenError> {
        match term {
            AstTerm::Int(n) => Ok(format_i64(*n)),
            AstTerm::Bool(b) => Ok(if *b { "true" } else { "false" }.to_owned()),
            AstTerm::Ident(name) => self.lower_ident(place, name),
            AstTerm::Let {
                name, value, body, ..
            } => self.lower_let(place, name, value, body),
            AstTerm::Fun { binders, body } => self.lower_fun(place, binders, body),
            AstTerm::Match {
                scrutinee,
                branches,
                ..
            } => self.lower_match(place, scrutinee, branches),
            AstTerm::App { head, args, .. } => self.lower_app(place, head, args),
            AstTerm::BigInt(_)
            | AstTerm::Forall { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => Err(RustGenError::at(
                place,
                format!("unsupported term in Rust emitter: `{term:?}`"),
            )),
        }
    }

    fn lower_ident(&self, place: &str, name: &str) -> Result<String, RustGenError> {
        if let Some((rust, _)) = self.locals.get(name) {
            return Ok(rust.clone());
        }
        if name == "Corelib.Init.Datatypes.true" {
            return Ok("true".to_owned());
        }
        if name == "Corelib.Init.Datatypes.false" {
            return Ok("false".to_owned());
        }
        if name == "Corelib.Init.Datatypes.nil" {
            return Ok(self.empty_list_expr());
        }
        let Some(short) = name.strip_prefix(PROOF_PREFIX) else {
            return Err(RustGenError::at(
                place,
                format!("unmapped identifier `{name}`"),
            ));
        };
        if let Some(val) = self.domains.const_ints().get(short) {
            return Ok(format_i64(*val));
        }
        if let Some(b) = self.domains.const_bools().get(short) {
            return Ok(if *b { "true" } else { "false" }.to_owned());
        }
        if let Some((ind, ctor)) = find_enum_ctor(self.domains, short) {
            return Ok(format!(
                "{ind}::{}",
                self.domains.names().rust_variant(ind, ctor)
            ));
        }
        if let Some((ind, ctor)) = find_payload_ctor(self.shape, self.domains, short) {
            return Ok(format!(
                "{ind}({ind}Case::{})",
                self.domains.names().rust_variant(ind, ctor)
            ));
        }
        if matches!(self.spec.get(short), Some(PrintedDef::Definition { .. })) {
            return Ok(format!("{}()", helper_fn_name(short)));
        }
        Err(RustGenError::at(
            place,
            format!("unmapped spec identifier `{name}`"),
        ))
    }

    fn lower_let(
        &self,
        place: &str,
        name: &str,
        value: &AstTerm,
        body: &AstTerm,
    ) -> Result<String, RustGenError> {
        let rust_name = safe_local_name(name);
        let val_kind = self.infer_kind(value);
        let val_expr = self
            .with_expected(Some(val_kind.clone()))
            .lower(place, value)?;
        let body_expr = self
            .with_local(name, rust_name.clone(), val_kind)
            .lower(place, body)?;
        Ok(format!(
            "{{\n    let {rust_name} = {val_expr};\n    {body_expr}\n}}"
        ))
    }

    fn lower_fun(
        &self,
        place: &str,
        binders: &[crate::Binder],
        body: &AstTerm,
    ) -> Result<String, RustGenError> {
        let Some(expected) = &self.expected else {
            return Err(RustGenError::at(
                place,
                "cannot lower bare `fun` without expected domain",
            ));
        };
        match expected {
            ValKind::Domain(FieldDomain::Set { lo, hi }) => {
                let [b] = binders else {
                    return Err(RustGenError::at(place, "expected 1-arg set predicate"));
                };
                if is_const_false(body) {
                    return Ok("Set::EMPTY".to_owned());
                }
                let var = safe_local_name(b.name());
                let pred = self
                    .with_local(b.name(), var.clone(), ValKind::Int)
                    .with_expected(Some(ValKind::Bool))
                    .lower(place, body)?;
                Ok(format!("Set::from_pred({lo}, {hi}, |{var}| {pred})"))
            }
            ValKind::Domain(FieldDomain::Fun { lo, hi, value }) => {
                let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
                let elem_ctx = self.with_expected(Some(ValKind::Domain(value.as_ref().clone())));
                let [b] = binders else {
                    return Err(RustGenError::at(place, "expected 1-arg function lambda"));
                };
                if b.name() == "_" {
                    let elem = elem_ctx.lower(place, body)?;
                    return Ok(format!("[{}; {len}]", maybe_narrow(&elem, value)));
                }
                let var = safe_local_name(b.name());
                let fill = fill_expr_for(value, self.domains);
                let body_expr = elem_ctx
                    .with_local(b.name(), var.clone(), ValKind::Int)
                    .lower(place, body)?;
                Ok(format!(
                    "crate::ops::tabulate({lo}, {fill}, |{var}| {})",
                    maybe_narrow(&body_expr, value)
                ))
            }
            ValKind::Domain(FieldDomain::Set2D {
                outer_lo,
                outer_hi,
                inner_lo,
                inner_hi,
            }) => self.lower_set2d_fun(
                place, binders, body, *outer_lo, *outer_hi, *inner_lo, *inner_hi,
            ),
            ValKind::Int
            | ValKind::Bool
            | ValKind::Node
            | ValKind::NodeOut
            | ValKind::Unknown
            | ValKind::Domain(_) => Err(RustGenError::at(
                place,
                "cannot lower `fun` for this expected type",
            )),
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Set2D lambda lowering forwards outer and inner range bounds"
    )]
    fn lower_set2d_fun(
        &self,
        place: &str,
        binders: &[crate::Binder],
        body: &AstTerm,
        outer_lo: i64,
        outer_hi: i64,
        inner_lo: i64,
        inner_hi: i64,
    ) -> Result<String, RustGenError> {
        let len = usize::try_from((outer_hi - outer_lo + 1).max(0)).unwrap_or(0);
        if binders.len() == 2 && is_const_false(body) {
            return Ok(format!("[Set::EMPTY; {len}]"));
        }
        let [bx, by] = binders else {
            return Err(RustGenError::at(place, "expected 2-arg `Set2D` lambda"));
        };
        let vx = safe_local_name(bx.name());
        let vy = safe_local_name(by.name());
        let pred = self
            .with_local(bx.name(), vx.clone(), ValKind::Int)
            .with_local(by.name(), vy.clone(), ValKind::Int)
            .with_expected(Some(ValKind::Bool))
            .lower(place, body)?;
        Ok(format!(
            "crate::ops::tabulate({outer_lo}, Set::EMPTY, |{vx}| Set::from_pred({inner_lo}, {inner_hi}, |{vy}| {pred}))"
        ))
    }

    fn lower_match(
        &self,
        place: &str,
        scrutinee: &AstTerm,
        branches: &[crate::MatchBranch],
    ) -> Result<String, RustGenError> {
        if branches.len() == 2
            && branches
                .iter()
                .any(|b| b.constructor() == "Corelib.Init.Datatypes.true")
            && branches
                .iter()
                .any(|b| b.constructor() == "Corelib.Init.Datatypes.false")
        {
            let cond = self
                .with_expected(Some(ValKind::Bool))
                .lower(place, scrutinee)?;
            let t_br = branches
                .iter()
                .find(|b| b.constructor() == "Corelib.Init.Datatypes.true")
                .ok_or_else(|| RustGenError::at(place, "missing true branch"))?;
            let f_br = branches
                .iter()
                .find(|b| b.constructor() == "Corelib.Init.Datatypes.false")
                .ok_or_else(|| RustGenError::at(place, "missing false branch"))?;
            let t_e = self.lower(place, t_br.body())?;
            let f_e = self.lower(place, f_br.body())?;
            return Ok(format!("if {cond} {{ {t_e} }} else {{ {f_e} }}"));
        }
        let scr_expr = self.with_expected(None).lower(place, scrutinee)?;
        let (ind_name, is_payload) = match self.infer_kind(scrutinee) {
            ValKind::Domain(FieldDomain::Enum(n)) => (n, false),
            ValKind::Domain(FieldDomain::Inductive(n)) => (n, true),
            ValKind::Int
            | ValKind::Bool
            | ValKind::Node
            | ValKind::NodeOut
            | ValKind::Unknown
            | ValKind::Domain(_) => {
                return Err(RustGenError::at(
                    place,
                    "cannot infer inductive type for `match`",
                ));
            }
        };
        let head = if is_payload {
            format!("match {scr_expr}.case() {{")
        } else {
            format!("match {scr_expr} {{")
        };
        let mut arms = Vec::with_capacity(branches.len());
        for br in branches {
            arms.push(self.lower_match_arm(place, &ind_name, is_payload, br)?);
        }
        Ok(format!("{head}\n{}\n}}", arms.join("\n")))
    }

    fn lower_match_arm(
        &self,
        place: &str,
        ind_name: &str,
        is_payload: bool,
        br: &crate::MatchBranch,
    ) -> Result<String, RustGenError> {
        if br.constructor() == "_" {
            let body = self.lower(place, br.body())?;
            return Ok(format!("_ => {body},"));
        }
        let ctor = br
            .constructor()
            .strip_prefix(PROOF_PREFIX)
            .unwrap_or(br.constructor());
        let rv = self.domains.names().rust_variant(ind_name, ctor);
        if !is_payload {
            let body = self.lower(place, br.body())?;
            return Ok(format!("{ind_name}::{rv} => {body},"));
        }
        let mut br_ctx = self.with_expected(self.expected.clone());
        let mut pat_fields = Vec::new();
        let param_doms = if ind_name == "Event" {
            self.domains.event_args(ctor)
        } else {
            self.domains
                .all_inductives()
                .get(ind_name)
                .and_then(|vs| vs.iter().find(|(vn, _)| vn == ctor))
                .map(|(_, ps)| ps.as_slice())
        };
        if let Some(param_doms) = param_doms {
            for (bname, (pname, pdom)) in br.binders().iter().zip(param_doms) {
                let ra = self.domains.names().rust_variant_arg(ind_name, ctor, pname);
                if bname == "_" {
                    pat_fields.push(format!("{ra}: _"));
                } else {
                    let local = safe_local_name(bname);
                    pat_fields.push(format!("{ra}: {local}"));
                    let access = if matches!(pdom, FieldDomain::IntRange { .. }) {
                        format!("i64::from({local})")
                    } else {
                        local
                    };
                    let _prev = br_ctx
                        .locals
                        .insert(bname.clone(), (access, ValKind::Domain(pdom.clone())));
                }
            }
        }
        let body = br_ctx.lower(place, br.body())?;
        if pat_fields.is_empty() {
            Ok(format!("{ind_name}Case::{rv} => {body},"))
        } else {
            Ok(format!(
                "{ind_name}Case::{rv} {{ {} }} => {body},",
                pat_fields.join(", ")
            ))
        }
    }

    pub(super) fn empty_list_expr(&self) -> String {
        match &self.expected {
            Some(ValKind::Domain(FieldDomain::Seq { max_len, elem })) => {
                format!(
                    "{}::EMPTY",
                    seq_struct_name(*max_len, &rust_type_for(elem, self.domains))
                )
            }
            Some(
                ValKind::NodeOut
                | ValKind::Int
                | ValKind::Bool
                | ValKind::Node
                | ValKind::Unknown
                | ValKind::Domain(_),
            )
            | None => {
                if self.domains.max_out_len() <= 1 {
                    "None".to_owned()
                } else {
                    "OutSeq::EMPTY".to_owned()
                }
            }
        }
    }
}
