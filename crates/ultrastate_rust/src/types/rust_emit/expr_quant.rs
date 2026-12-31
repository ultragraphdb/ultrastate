// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Lowers list, quantifier, majority, sequence, and table Rocq builtins via iterator chains.

use super::expr::LowerCtx;
use super::expr_kind::{helper_fn_name, maybe_narrow, safe_local_name, ValKind, PROOF_PREFIX};
use super::fill_expr_for;
use crate::{Arg, AstTerm, FieldDomain, PrintedDef, RustGenError};

fn returns_bool(ty: &AstTerm) -> bool {
    let mut cur = ty;
    while let AstTerm::Forall { body, .. } = cur {
        cur = body;
    }
    matches!(cur, AstTerm::Ident(s) if s == "Corelib.Init.Datatypes.bool")
}

impl LowerCtx<'_> {
    pub(super) fn try_lower_list_builtin(
        &self,
        place: &str,
        qname: &str,
        args: &[Arg],
    ) -> Result<Option<String>, RustGenError> {
        let out = match qname {
            "Corelib.Init.Datatypes.nil" => self.empty_list_expr(),
            "Corelib.Init.Datatypes.cons" => self.lower_cons(place, args)?,
            "Corelib.Init.Datatypes.app" => self.lower_list_app(place, args)?,
            "Stdlib.Lists.List.forallb" => self.lower_quant(place, "all", args)?,
            "Stdlib.Lists.List.existsb" => self.lower_quant(place, "any", args)?,
            "UltraState.Ranges.choose" => self.lower_choose(place, args)?,
            "UltraState.Majority.card" => self.lower_card(place, args)?,
            "UltraState.Majority.majb" => self.lower_majb(place, args)?,
            "UltraState.Majority.subsetb" => self.lower_subsetb(place, args)?,
            "Corelib.Lists.ListDef.map" => self.lower_map(place, args)?,
            "UltraState.Sequences.len" => {
                let s = self.with_expected(None).lower(
                    place,
                    args.last()
                        .ok_or_else(|| RustGenError::at(place, "len arg"))?
                        .term(),
                )?;
                format!("i64::try_from({s}.len()).unwrap_or(i64::MAX)")
            }
            "UltraState.Sequences.nilb" => {
                let s = self.with_expected(None).lower(
                    place,
                    args.last()
                        .ok_or_else(|| RustGenError::at(place, "nilb arg"))?
                        .term(),
                )?;
                format!("{s}.is_empty()")
            }
            "UltraState.Sequences.elt" => self.lower_elt(place, args)?,
            "UltraState.Tables.tabulate" => self.lower_tabulate(place, args)?,
            "UltraState.Tables.look" => self.lower_look(place, args)?,
            _ => return Ok(None),
        };
        Ok(Some(out))
    }

    fn lower_range_iter(&self, place: &str, term: &AstTerm) -> Result<String, RustGenError> {
        let AstTerm::App { head, args, .. } = term else {
            let s = self.with_expected(None).lower(place, term)?;
            return Ok(format!("{s}.as_slice().iter().copied()"));
        };
        let AstTerm::Ident(name) = head.as_ref() else {
            return Err(RustGenError::at(place, "unsupported range expression"));
        };
        if name == "UltraState.Majority.members" && args.len() == 1 {
            let n = self
                .with_expected(Some(ValKind::Int))
                .lower(place, args[0].term())?;
            return Ok(format!("(0..{n})"));
        }
        if name == "UltraState.Ranges.zr" && args.len() == 2 {
            let lo = self
                .with_expected(Some(ValKind::Int))
                .lower(place, args[0].term())?;
            let hi = self
                .with_expected(Some(ValKind::Int))
                .lower(place, args[1].term())?;
            return Ok(format!("({lo}..={hi})"));
        }
        let s = self.with_expected(None).lower(place, term)?;
        Ok(format!("{s}.as_slice().iter().copied()"))
    }

    fn lower_quant(&self, place: &str, method: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let n = args.len();
        if n < 2 {
            return Err(RustGenError::at(place, "malformed forallb/existsb"));
        }
        let iter = self.lower_range_iter(place, args[n - 1].term())?;
        let (var, body) = self.lower_pred_closure(place, args[n - 2].term())?;
        Ok(format!("{iter}.{method}(|{var}| {body})"))
    }

    fn lower_choose(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let [list_t, pred_t] = args else {
            return Err(RustGenError::at(place, "malformed `choose`"));
        };
        let iter = self.lower_range_iter(place, list_t.term())?;
        let (var, body) = self.lower_pred_closure(place, pred_t.term())?;
        Ok(format!("{iter}.find(|&{var}| {body}).unwrap_or(0)"))
    }

    fn lower_card(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let [n_t, pred_t] = args else {
            return Err(RustGenError::at(place, "malformed `card`"));
        };
        let n = self
            .with_expected(Some(ValKind::Int))
            .lower(place, n_t.term())?;
        let (var, body) = self.lower_pred_closure(place, pred_t.term())?;
        Ok(format!(
            "i64::try_from((0..{n}).filter(|&{var}| {body}).count()).unwrap_or(i64::MAX)"
        ))
    }

    fn lower_majb(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let [n_t, pred_t] = args else {
            return Err(RustGenError::at(place, "malformed `majb`"));
        };
        let n = self
            .with_expected(Some(ValKind::Int))
            .lower(place, n_t.term())?;
        let (var, body) = self.lower_pred_closure(place, pred_t.term())?;
        Ok(format!(
            "{n} < 2 * i64::try_from((0..{n}).filter(|&{var}| {body}).count()).unwrap_or(i64::MAX)"
        ))
    }

    fn lower_subsetb(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let [n_t, a_t, b_t] = args else {
            return Err(RustGenError::at(place, "malformed `subsetb`"));
        };
        let n = self
            .with_expected(Some(ValKind::Int))
            .lower(place, n_t.term())?;
        let var = self.fresh_local("s_idx");
        let a_call = self.lower_set_eval(place, a_t.term(), &var)?;
        let b_call = self.lower_set_eval(place, b_t.term(), &var)?;
        Ok(format!("(0..{n}).all(|{var}| !({a_call}) || ({b_call}))"))
    }

    fn fresh_local(&self, base: &str) -> String {
        if !self.locals.values().any(|(r, _)| r == base) {
            return base.to_owned();
        }
        let mut idx = 0usize;
        loop {
            let cand = format!("{base}_{idx}");
            if !self.locals.values().any(|(r, _)| r == &cand) {
                return cand;
            }
            idx += 1;
        }
    }

    fn lower_pred_closure(
        &self,
        place: &str,
        pred: &AstTerm,
    ) -> Result<(String, String), RustGenError> {
        if let AstTerm::Fun { binders, body } = pred {
            let [b] = binders.as_slice() else {
                return Err(RustGenError::at(place, "expected 1-arg closure"));
            };
            let var = safe_local_name(b.name());
            let body_e = self
                .with_local(b.name(), var.clone(), ValKind::Int)
                .with_expected(Some(ValKind::Bool))
                .lower(place, body)?;
            return Ok((var, body_e));
        }
        let var = self.fresh_local("s_idx");
        let call = self.lower_set_eval(place, pred, &var)?;
        Ok((var, call))
    }

    fn lower_set_eval(
        &self,
        place: &str,
        term: &AstTerm,
        var: &str,
    ) -> Result<String, RustGenError> {
        if let AstTerm::Fun { binders, body } = term {
            if let [b] = binders.as_slice() {
                return self
                    .with_local(b.name(), var.to_owned(), ValKind::Int)
                    .with_expected(Some(ValKind::Bool))
                    .lower(place, body);
            }
        }
        if let Some(call) = self.try_lower_partial_pred(place, term, var)? {
            return Ok(call);
        }
        let kind = self.infer_kind(term);
        let expr = self.with_expected(None).lower(place, term)?;
        match kind {
            ValKind::Domain(FieldDomain::Set { lo, hi }) => {
                let w = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
                Ok(format!("{expr}.contains({lo}, {w}, {var})"))
            }
            ValKind::Int
            | ValKind::Bool
            | ValKind::Node
            | ValKind::NodeOut
            | ValKind::Unknown
            | ValKind::Domain(_) => Err(RustGenError::at(
                place,
                format!("expected set or predicate in `subsetb`/`majb`, got `{kind:?}`"),
            )),
        }
    }

    fn try_lower_partial_pred(
        &self,
        place: &str,
        term: &AstTerm,
        var: &str,
    ) -> Result<Option<String>, RustGenError> {
        let AstTerm::App { head, args, .. } = term else {
            return Ok(None);
        };
        let AstTerm::Ident(qname) = head.as_ref() else {
            return Ok(None);
        };
        let Some(short) = qname.strip_prefix(PROOF_PREFIX) else {
            return Ok(None);
        };
        let Some(PrintedDef::Definition { body, ty, .. }) = self.spec.get(short) else {
            return Ok(None);
        };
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
        if binders.len() != args.len() + 1 || !returns_bool(ty) {
            return Ok(None);
        }
        let skip_const = args.len() + 1 == binders.len()
            && binders.first().is_some_and(
                |b| matches!(b.ty(), AstTerm::Ident(t) if t == "Proof.Spec.Constants"),
            );
        let mut call_args = Vec::new();
        for (idx, a) in args.iter().enumerate() {
            if idx == 0 && skip_const {
                continue;
            }
            let exp = binders
                .get(idx)
                .map(|b| ValKind::from_ast_ty(b.ty(), self.domains));
            call_args.push(self.with_expected(exp).lower(place, a.term())?);
        }
        call_args.push(var.to_owned());
        Ok(Some(format!(
            "{}({})",
            helper_fn_name(short),
            call_args.join(", ")
        )))
    }

    fn lower_map(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let n = args.len();
        if n < 2 {
            return Err(RustGenError::at(place, "malformed `map`"));
        }
        let iter = self.lower_range_iter(place, args[n - 1].term())?;
        let AstTerm::Fun { binders, body } = args[n - 2].term() else {
            return Err(RustGenError::at(place, "`map` requires inline `fun`"));
        };
        let [b] = binders.as_slice() else {
            return Err(RustGenError::at(place, "`map` expects 1-arg `fun`"));
        };
        let var = safe_local_name(b.name());
        let elem_dom = match &self.expected {
            Some(ValKind::Domain(FieldDomain::Seq { elem, .. })) => Some(elem.as_ref().clone()),
            Some(
                ValKind::Int
                | ValKind::Bool
                | ValKind::Node
                | ValKind::NodeOut
                | ValKind::Unknown
                | ValKind::Domain(_),
            )
            | None => None,
        };
        let body_raw = self
            .with_local(b.name(), var.clone(), ValKind::Int)
            .with_expected(elem_dom.clone().map(ValKind::Domain))
            .lower(place, body)?;
        let body_e = elem_dom
            .as_ref()
            .map_or_else(|| body_raw.clone(), |d| maybe_narrow(&body_raw, d));
        if self.domains.max_out_len() <= 1 && matches!(self.expected, Some(ValKind::NodeOut)) {
            return Ok(format!(
                "match {iter}.next() {{ Some({var}) => Some({body_e}), None => None }}"
            ));
        }
        let empty = self.empty_list_expr();
        Ok(format!(
            "{iter}.fold({empty}, |acc, {var}| acc.push({body_e}))"
        ))
    }

    fn lower_elt(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let n = args.len();
        if n < 3 {
            return Err(RustGenError::at(place, "malformed `elt`"));
        }
        let seq_term = args[n - 2].term();
        let d_raw = self.with_expected(None).lower(place, args[n - 3].term())?;
        let elem_dom = match self.infer_kind(seq_term) {
            ValKind::Domain(FieldDomain::Seq { elem, .. }) => Some(elem),
            ValKind::Int
            | ValKind::Bool
            | ValKind::Node
            | ValKind::NodeOut
            | ValKind::Unknown
            | ValKind::Domain(_) => None,
        };
        let d = elem_dom
            .as_deref()
            .map_or_else(|| d_raw.clone(), |dom| maybe_narrow(&d_raw, dom));
        let s = self.with_expected(None).lower(place, seq_term)?;
        let i = self
            .with_expected(Some(ValKind::Int))
            .lower(place, args[n - 1].term())?;
        let call = format!("crate::ops::seq_elt({d}, {s}.as_slice(), {i})");
        if elem_dom
            .as_deref()
            .is_some_and(|dom| matches!(dom, FieldDomain::IntRange { .. }))
        {
            Ok(format!("i64::from({call})"))
        } else {
            Ok(call)
        }
    }

    fn lower_tabulate(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let n = args.len();
        if n < 3 {
            return Err(RustGenError::at(place, "malformed `tabulate`"));
        }
        let lo = self
            .with_expected(Some(ValKind::Int))
            .lower(place, args[n - 3].term())?;
        let Some(ValKind::Domain(FieldDomain::Table { elem, .. })) = &self.expected else {
            return Err(RustGenError::at(place, "`tabulate` requires table domain"));
        };
        let fill = fill_expr_for(elem, self.domains);
        let AstTerm::Fun { binders, body } = args[n - 1].term() else {
            return Err(RustGenError::at(place, "`tabulate` requires inline `fun`"));
        };
        let [b] = binders.as_slice() else {
            return Err(RustGenError::at(place, "`tabulate` expects 1-arg `fun`"));
        };
        let var = safe_local_name(b.name());
        let body_e = self
            .with_local(b.name(), var.clone(), ValKind::Int)
            .with_expected(Some(ValKind::Domain(elem.as_ref().clone())))
            .lower(place, body)?;
        Ok(format!(
            "crate::ops::tabulate({lo}, {fill}, |{var}| {})",
            maybe_narrow(&body_e, elem)
        ))
    }

    fn lower_look(&self, place: &str, args: &[Arg]) -> Result<String, RustGenError> {
        let n = args.len();
        if n < 4 {
            return Err(RustGenError::at(place, "malformed `look`"));
        }
        let tab_term = args[n - 2].term();
        let d_raw = self.with_expected(None).lower(place, args[n - 4].term())?;
        let elem_dom = match self.infer_kind(tab_term) {
            ValKind::Domain(FieldDomain::Table { elem, .. }) => Some(elem),
            ValKind::Int
            | ValKind::Bool
            | ValKind::Node
            | ValKind::NodeOut
            | ValKind::Unknown
            | ValKind::Domain(_) => None,
        };
        let d = elem_dom
            .as_deref()
            .map_or_else(|| d_raw.clone(), |dom| maybe_narrow(&d_raw, dom));
        let lo = self
            .with_expected(Some(ValKind::Int))
            .lower(place, args[n - 3].term())?;
        let s = self.with_expected(None).lower(place, tab_term)?;
        let x = self
            .with_expected(Some(ValKind::Int))
            .lower(place, args[n - 1].term())?;
        let call = format!("crate::ops::look({d}, {lo}, &{s}, {x})");
        if elem_dom
            .as_deref()
            .is_some_and(|dom| matches!(dom, FieldDomain::IntRange { .. }))
        {
            Ok(format!("i64::from({call})"))
        } else {
            Ok(call)
        }
    }
}
