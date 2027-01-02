// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Match expression lowering (bool, `Event`, and fieldless enums without wildcard arms).

use std::collections::BTreeSet;

use super::expr::{strip_outer_parens, ClusterExprCtx, LocalTy, SPEC_PREFIX};
use crate::{AstTerm, MatchBranch, RustGenError};

impl ClusterExprCtx<'_> {
    pub(super) fn lower_match(
        &self,
        place: &str,
        scrutinee: &AstTerm,
        branches: &[MatchBranch],
        owned_hist: bool,
        is_set: bool,
    ) -> Result<String, RustGenError> {
        if branches.len() == 2
            && branches
                .iter()
                .any(|b| b.constructor() == "Corelib.Init.Datatypes.true")
            && branches
                .iter()
                .any(|b| b.constructor() == "Corelib.Init.Datatypes.false")
        {
            let cond = self.lower(place, scrutinee)?;
            let t_br = branches
                .iter()
                .find(|b| b.constructor() == "Corelib.Init.Datatypes.true")
                .ok_or_else(|| RustGenError::at(place, "missing true branch"))?;
            let f_br = branches
                .iter()
                .find(|b| b.constructor() == "Corelib.Init.Datatypes.false")
                .ok_or_else(|| RustGenError::at(place, "missing false branch"))?;
            return Ok(format!(
                "if {} {{ {} }} else {{ {} }}",
                strip_outer_parens(&cond),
                self.lower_branch_body(place, t_br.body(), owned_hist, is_set)?,
                self.lower_branch_body(place, f_br.body(), owned_hist, is_set)?
            ));
        }
        let scr_ty = self.infer_ty(scrutinee);
        let scr_e = self.lower(place, scrutinee)?;
        match scr_ty {
            LocalTy::Event => self.lower_event_match(place, &scr_e, branches, owned_hist, is_set),
            LocalTy::Enum(ename) => {
                self.lower_enum_match(place, &ename, &scr_e, branches, owned_hist, is_set)
            }
            LocalTy::Int
            | LocalTy::Bool
            | LocalTy::Node
            | LocalTy::NodeOut
            | LocalTy::State
            | LocalTy::Record(_)
            | LocalTy::Set(..)
            | LocalTy::Set2D(..)
            | LocalTy::Fun(..)
            | LocalTy::Seq
            | LocalTy::Unknown => Err(RustGenError::at(
                place,
                format!("unsupported match scrutinee type in cluster expr: {scr_ty:?}"),
            )),
        }
    }

    fn lower_event_match(
        &self,
        place: &str,
        scr_e: &str,
        branches: &[MatchBranch],
        owned_hist: bool,
        is_set: bool,
    ) -> Result<String, RustGenError> {
        let mut covered = BTreeSet::new();
        let mut arms = Vec::new();
        let mut wildcard_body = None;
        for br in branches {
            let body = self.lower_branch_body(place, br.body(), owned_hist, is_set)?;
            if br.constructor() == "_" {
                wildcard_body = Some(body);
                continue;
            }
            let ctor = br
                .constructor()
                .strip_prefix(SPEC_PREFIX)
                .unwrap_or(br.constructor());
            let _c = covered.insert(ctor.to_owned());
            arms.push(format!("{} => {body},", self.event_case_pat(ctor)));
        }
        if let Some(body) = wildcard_body {
            let rest_pats: Vec<String> = self
                .shape
                .event()
                .variants()
                .iter()
                .filter(|v| !covered.contains(v.name()))
                .map(|v| self.event_case_pat(v.name()))
                .collect();
            if !rest_pats.is_empty() {
                arms.push(format!("{} => {body},", rest_pats.join(" | ")));
            }
        }
        Ok(format!("match {scr_e}.case() {{\n{}\n}}", arms.join("\n")))
    }

    fn event_case_pat(&self, ctor: &str) -> String {
        let rv = self.domains.names().rust_variant("Event", ctor);
        let args = self.domains.event_args(ctor).unwrap_or(&[]);
        if args.is_empty() {
            format!("{}::EventCase::{rv}", self.crate_name)
        } else {
            format!("{}::EventCase::{rv} {{ .. }}", self.crate_name)
        }
    }

    fn lower_enum_match(
        &self,
        place: &str,
        ename: &str,
        scr_e: &str,
        branches: &[MatchBranch],
        owned_hist: bool,
        is_set: bool,
    ) -> Result<String, RustGenError> {
        let mut covered = BTreeSet::new();
        let mut arms = Vec::new();
        let mut wildcard_body = None;
        for br in branches {
            let body = self.lower_branch_body(place, br.body(), owned_hist, is_set)?;
            if br.constructor() == "_" {
                wildcard_body = Some(body);
                continue;
            }
            let ctor = br
                .constructor()
                .strip_prefix(SPEC_PREFIX)
                .unwrap_or(br.constructor());
            let _c = covered.insert(ctor.to_owned());
            let rv = self.domains.names().rust_variant(ename, ctor);
            arms.push(format!("{}::{ename}::{rv} => {body},", self.crate_name));
        }
        if let Some(body) = wildcard_body {
            if let Some(vars) = self.domains.all_enums().get(ename) {
                let rest: Vec<String> = vars
                    .iter()
                    .filter(|v| !covered.contains(*v))
                    .map(|v| {
                        let rv = self.domains.names().rust_variant(ename, v);
                        format!("{}::{ename}::{rv}", self.crate_name)
                    })
                    .collect();
                if !rest.is_empty() {
                    arms.push(format!("{} => {body},", rest.join(" | ")));
                }
            }
        }
        Ok(format!("match {scr_e} {{\n{}\n}}", arms.join("\n")))
    }
}
