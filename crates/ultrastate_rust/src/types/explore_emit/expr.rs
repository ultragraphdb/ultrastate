// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Context, identifier/match lowering, and history update emission for cluster expressions.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::{contains_ident, rust_ident};
use crate::{
    AstTerm, ClusterSchema, CoreDomains, CoreShape, HistoryField, PrintedCluster, PrintedDef,
    PrintedSpec, RustGenError,
};

pub(super) const SPEC_PREFIX: &str = "Proof.Spec.";
pub(super) const EXEC_PREFIX: &str = "Proof.Exec.";

pub(super) struct ClusterExprCtx<'a> {
    pub(super) crate_name: &'a str,
    pub(super) spec: &'a PrintedSpec,
    pub(super) cluster: &'a PrintedCluster,
    pub(super) shape: &'a CoreShape,
    pub(super) domains: &'a CoreDomains,
    pub(super) schema: &'a ClusterSchema,
    pub(super) locals: BTreeMap<String, (String, LocalTy)>,
    pub(super) helpers_needed: Rc<RefCell<BTreeSet<String>>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum LocalTy {
    Int,
    Bool,
    Node,
    NodeOut,
    Event,
    State,
    Record(String),
    Enum(String),
    Set(i64, i64),
    Set2D(i64, i64, i64, i64),
    Fun(i64, i64, Box<LocalTy>),
    Seq,
    Unknown,
}

impl<'a> ClusterExprCtx<'a> {
    pub(super) fn new(
        crate_name: &'a str,
        spec: &'a PrintedSpec,
        cluster: &'a PrintedCluster,
        shape: &'a CoreShape,
        domains: &'a CoreDomains,
        schema: &'a ClusterSchema,
    ) -> Self {
        Self {
            crate_name,
            spec,
            cluster,
            shape,
            domains,
            schema,
            locals: BTreeMap::new(),
            helpers_needed: Rc::new(RefCell::new(BTreeSet::new())),
        }
    }

    pub(super) fn clone_empty_locals(&self) -> Self {
        Self {
            crate_name: self.crate_name,
            spec: self.spec,
            cluster: self.cluster,
            shape: self.shape,
            domains: self.domains,
            schema: self.schema,
            locals: BTreeMap::new(),
            helpers_needed: Rc::clone(&self.helpers_needed),
        }
    }

    pub(super) fn with_local(&self, rocq: &str, rust: String, ty: LocalTy) -> Self {
        let mut locals = self.locals.clone();
        let _p = locals.insert(rocq.to_owned(), (rust, ty));
        Self {
            crate_name: self.crate_name,
            spec: self.spec,
            cluster: self.cluster,
            shape: self.shape,
            domains: self.domains,
            schema: self.schema,
            locals,
            helpers_needed: Rc::clone(&self.helpers_needed),
        }
    }

    pub(super) fn lower(&self, place: &str, term: &AstTerm) -> Result<String, RustGenError> {
        match term {
            AstTerm::Int(n) => Ok(format!("{n}_i64")),
            AstTerm::Bool(b) => Ok(if *b { "true" } else { "false" }.to_owned()),
            AstTerm::Ident(name) => self.lower_ident(place, name),
            AstTerm::Let {
                name, value, body, ..
            } => {
                let rname = rust_ident(name);
                let v_e = self.lower(place, value)?;
                let v_ty = self.infer_ty(value);
                let b_e = self
                    .with_local(name, rname.clone(), v_ty)
                    .lower(place, body)?;
                Ok(format!("{{\n    let {rname} = {v_e};\n    {b_e}\n}}"))
            }
            AstTerm::Fun { body, .. } => self.lower(place, body),
            AstTerm::Match {
                scrutinee,
                branches,
                ..
            } => self.lower_match(place, scrutinee, branches, false, false),
            AstTerm::App { head, args, .. } => self.lower_app(place, head, args),
            AstTerm::BigInt(_)
            | AstTerm::Forall { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => Err(RustGenError::at(
                place,
                format!("unsupported term in cluster expression lowering: {term:?}"),
            )),
        }
    }

    pub(super) fn lower_owned_hist(
        &self,
        place: &str,
        term: &AstTerm,
        is_set: bool,
    ) -> Result<String, RustGenError> {
        match term {
            AstTerm::Let {
                name, value, body, ..
            } => {
                let rname = rust_ident(name);
                let v_e = self.lower(place, value)?;
                let v_ty = self.infer_ty(value);
                let b_e = self
                    .with_local(name, rname.clone(), v_ty)
                    .lower_owned_hist(place, body, is_set)?;
                Ok(format!("{{\n    let {rname} = {v_e};\n    {b_e}\n}}"))
            }
            AstTerm::Match {
                scrutinee,
                branches,
                ..
            } => self.lower_match(place, scrutinee, branches, true, is_set),
            AstTerm::App { head, .. } if self.is_hist_getter(head) => {
                Ok(format!("{}.clone()", self.lower(place, term)?))
            }
            AstTerm::Ident(_)
            | AstTerm::Int(_)
            | AstTerm::BigInt(_)
            | AstTerm::Bool(_)
            | AstTerm::App { .. }
            | AstTerm::Fun { .. }
            | AstTerm::Forall { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => {
                let raw = self.lower(place, term)?;
                if is_set {
                    Ok(raw.replace("concat_vec(", "concat_set("))
                } else {
                    Ok(raw)
                }
            }
        }
    }

    fn is_hist_getter(&self, head: &AstTerm) -> bool {
        let AstTerm::Ident(qname) = head else {
            return false;
        };
        let Some(short) = qname.strip_prefix(EXEC_PREFIX) else {
            return false;
        };
        self.schema.histories().iter().any(|h| h.x_name() == short)
    }

    fn lower_ident(&self, place: &str, name: &str) -> Result<String, RustGenError> {
        if let Some((r, _)) = self.locals.get(name) {
            return Ok(r.clone());
        }
        if name == "Corelib.Init.Datatypes.true" {
            return Ok("true".to_owned());
        }
        if name == "Corelib.Init.Datatypes.false" {
            return Ok("false".to_owned());
        }
        if name == "Corelib.Init.Datatypes.nil" {
            return Ok("Vec::new()".to_owned());
        }
        if let Some(short) = name.strip_prefix(SPEC_PREFIX) {
            if let Some(v) = self.domains.const_ints().get(short) {
                return Ok(format!("{v}_i64"));
            }
            if let Some(b) = self.domains.const_bools().get(short) {
                return Ok(if *b { "true" } else { "false" }.to_owned());
            }
            for (ename, vars) in self.domains.all_enums() {
                if vars.iter().any(|v| v == short) {
                    let rv = self.domains.names().rust_variant(ename, short);
                    return Ok(format!("{}::{ename}::{rv}", self.crate_name));
                }
            }
            if let Some(PrintedDef::Definition { body, .. }) = self
                .cluster
                .spec_defs()
                .get(short)
                .or_else(|| self.spec.get(short))
            {
                return self.lower(place, body);
            }
        }
        Err(RustGenError::at(
            place,
            format!("unmapped cluster identifier `{name}`"),
        ))
    }

    pub(super) fn lower_branch_body(
        &self,
        place: &str,
        body: &AstTerm,
        owned_hist: bool,
        is_set: bool,
    ) -> Result<String, RustGenError> {
        if owned_hist {
            self.lower_owned_hist(place, body, is_set)
        } else {
            self.lower(place, body)
        }
    }
}

pub(super) fn emit_hist_update_fn(
    out: &mut String,
    ctx: &ClusterExprCtx<'_>,
    hist: &HistoryField,
    place: &str,
) -> Result<(), RustGenError> {
    let name = rust_ident(hist.name());
    let ret_ty = super::hist_rust_ty(hist);
    let (arg_names, body) = peel_fun_all(hist.take_x_expr());
    let mut c = ctx
        .with_local("sx", "sx".to_owned(), LocalTy::State)
        .with_local("p", "p".to_owned(), LocalTy::Int)
        .with_local("e", "ev".to_owned(), LocalTy::Event)
        .with_local("r", "res".to_owned(), LocalTy::NodeOut);
    for (idx_pos, arg_name) in arg_names.iter().enumerate() {
        c = c.with_local(arg_name, format!("q{idx_pos}"), LocalTy::Int);
    }
    let expr = c.lower_owned_hist(place, body, hist.is_set())?;
    let wrapped = if hist.indices().is_empty() {
        expr
    } else {
        let mut inner = expr;
        for (idx_pos, idx) in hist.indices().iter().enumerate().rev() {
            let lo = idx.lo();
            inner = format!(
                "std::array::from_fn(|qi{idx_pos}| {{ let q{idx_pos} = {lo}_i64 + i64::try_from(qi{idx_pos}).unwrap_or(0); {inner} }})"
            );
        }
        inner
    };
    let sx_p = if contains_ident(&wrapped, "sx") {
        "sx"
    } else {
        "_sx"
    };
    let p_p = if contains_ident(&wrapped, "p") {
        "p"
    } else {
        "_p"
    };
    let ev_p = if contains_ident(&wrapped, "ev") {
        "ev"
    } else {
        "_ev"
    };
    let res_p = if contains_ident(&wrapped, "res") {
        "res"
    } else {
        "_res"
    };
    out.push_str(&format!(
        "fn update_hist_{name}({sx_p}: &ClusterState, {p_p}: i64, {ev_p}: {crate_name}::Event, {res_p}: {crate_name}::NodeOut) -> {ret_ty} {{\n    \
             {wrapped}\n}}\n\n",
        crate_name = ctx.crate_name
    ));
    Ok(())
}

fn peel_fun_all(term: &AstTerm) -> (Vec<String>, &AstTerm) {
    let mut names = Vec::new();
    let mut cur = term;
    while let AstTerm::Fun { binders, body } = cur {
        names.extend(binders.iter().map(|b| b.name().to_owned()));
        cur = body;
    }
    (names, cur)
}

pub(super) fn strip_outer_parens(mut s: &str) -> &str {
    while s.starts_with('(') && s.ends_with(')') {
        let mut depth = 0usize;
        let mut wraps_all = true;
        for (i, ch) in s.char_indices() {
            if ch == '(' {
                depth += 1;
            } else if ch == ')' {
                depth -= 1;
                if depth == 0 && i + 1 < s.len() {
                    wraps_all = false;
                    break;
                }
            }
        }
        if wraps_all && depth == 0 {
            s = &s[1..s.len() - 1];
        } else {
            break;
        }
    }
    s
}
