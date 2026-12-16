// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind, Scope};

use super::Printer;
use super::printer_case::tag_of;
use crate::types::env::Env;
use crate::types::top_case::TopCase;
use crate::utils::code::{bare, calls, unblock, uses};
use crate::utils::hoist::hoist;
use crate::utils::let_uses::visit_calls;
use crate::utils::names::{cite, snake, variant_name};
use crate::utils::tidy::tidy;
use crate::{FnGroup, FnItem, GenError, RustType};

/// The definitions the crate exports: the node's step and initial state.
pub(super) const PUBLIC: [&str; 2] = ["Step", "InitNode"];

/// A printed body: its code and type, the parameters' locals, and every local it took.
type Body = (String, RustType, Vec<String>, HashSet<String>);

impl Printer<'_> {
    /// Prints the function `name` of `def` with parameters of `tys`, its body printed for the
    /// sequence or bitset struct `seq` when one is given; returns its result type.
    ///
    /// A local takes no name of a function the body calls. The name of an instance printed
    /// while the body is printed is known only once printed, so the body is printed again,
    /// with those names refused, while a local it took names a function it calls.
    pub(super) fn print_instance(
        &mut self,
        def: DefId,
        tys: &[RustType],
        seq: Option<&RustType>,
        name: &str,
    ) -> Result<RustType, GenError> {
        let info = self.spec().def(def);
        let def_name = info.name.as_str();
        let at = self.model.module().definition_location(def);
        let DefBody::Expr(body) = &info.body else {
            return Err(GenError::unsupported(
                format!("the function definition {def_name}"),
                Some(at),
            ));
        };
        self.claim_fn(name, &format!("the operator {def_name}"), Some(at.clone()))?;
        let mut refused = HashSet::new();
        loop {
            let saved = self.checkpoint();
            let start = self.fns.len();
            let (code, ty, names, taken) = self.print_body(def, body, tys, seq, name, &refused)?;
            let clashes = self.clashes(&code, start, &arm_names(name, body), &taken);
            if clashes.is_empty() {
                let suffix = seq.and_then(RustType::built_name);
                let doc = format!(
                    "/// From `{def_name}` ({}){}.\n",
                    cite(&at),
                    suffix.map(|s| format!(", as `{s}`")).unwrap_or_default()
                );
                self.finish(def_name, name, (&doc, &code), &ty, (&names, tys))?;
                return Ok(ty);
            }
            self.rollback(saved);
            refused.extend(clashes);
        }
    }

    /// The body of the function `name` of `def`, its locals taking no name of `refused`.
    fn print_body(
        &mut self,
        def: DefId,
        body: &Expr,
        tys: &[RustType],
        seq: Option<&RustType>,
        name: &str,
        refused: &HashSet<String>,
    ) -> Result<Body, GenError> {
        let info = self.spec().def(def);
        let saved_used = std::mem::replace(&mut self.used, arm_names(name, body));
        let saved_taken = std::mem::take(&mut self.taken);
        let saved_open = std::mem::take(&mut self.open);
        let mut hidden = self.calls_in(body);
        hidden.extend(refused.iter().cloned());
        let saved_hidden = std::mem::replace(&mut self.hidden, hidden);
        let names = self.param_locals(def);
        let mut env = Env::new(info.module);
        for (slot, (n, t)) in names.iter().zip(tys).enumerate() {
            env.bind(slot, n.clone(), t.clone());
        }
        let saved_top = self.top.take();
        if matches!(body.kind, ExprKind::Case { .. }) {
            self.top = Some(TopCase {
                name: name.to_owned(),
                def_name: info.name.as_str().to_owned(),
                params: names.iter().cloned().zip(tys.iter().cloned()).collect(),
            });
        }
        let printed = self.ex(def, body, &mut env, seq);
        self.top = saved_top;
        self.used = saved_used;
        self.open = saved_open;
        self.hidden = saved_hidden;
        let taken = std::mem::replace(&mut self.taken, saved_taken);
        let (code, ty) = printed?;
        Ok((code, ty, names, taken))
    }

    /// The locals of `taken` that name a function `code`, or an arm of `arms` printed since
    /// function `start`, calls.
    fn clashes(
        &self,
        code: &str,
        start: usize,
        arms: &HashSet<String>,
        taken: &HashSet<String>,
    ) -> Vec<String> {
        let arm_codes: Vec<&str> = self
            .fns
            .iter()
            .skip(start)
            .filter(|f| arms.contains(f.name()))
            .map(FnItem::code)
            .collect();
        let mut clashes: Vec<String> = taken
            .iter()
            .filter(|local| self.fns.iter().any(|f| f.name() == local.as_str()))
            .filter(|local| calls(code, local) || arm_codes.iter().any(|arm| calls(arm, local)))
            .cloned()
            .collect();
        clashes.sort();
        clashes
    }

    /// Adds the function `name` from the definition `def_name`, with the doc line and body of
    /// `doc_code`, result type `ty` and the parameters `names` of types `tys`.
    fn finish(
        &mut self,
        def_name: &str,
        name: &str,
        (doc, code): (&str, &str),
        ty: &RustType,
        (names, tys): (&[String], &[RustType]),
    ) -> Result<(), GenError> {
        let fn_names: Vec<String> = self.fns.iter().map(|f| f.name().to_owned()).collect();
        let code = unblock(&bare(&tidy(&hoist(code, names, &fn_names))?));
        let mut params = Vec::new();
        for (n, t) in names.iter().zip(tys) {
            let n = if uses(&code, n) {
                n.clone()
            } else {
                format!("_{n}")
            };
            params.push(format!("{n}: {}", t.compute_type()?));
        }
        let public = PUBLIC.contains(&def_name);
        let code = format!(
            "{doc}{}{}fn {name}({}) -> {} {{\n    {code}\n}}\n",
            if public { "#[must_use]\n" } else { "" },
            if public { "pub " } else { "" },
            params.join(", "),
            ty.compute_type()?
        );
        let group = if def_name == "Step" {
            FnGroup::Step
        } else {
            FnGroup::Op
        };
        self.fns.push(FnItem::new(name, code, group, public));
        Ok(())
    }

    /// A fresh local for each parameter of `def`, named after it.
    fn param_locals(&mut self, def: DefId) -> Vec<String> {
        let params = self.spec().param_names.get(&def);
        params
            .into_iter()
            .flatten()
            .map(|n| self.fresh(&snake(n.as_str())))
            .collect()
    }

    /// The Rust names of the module-level definitions `body` calls, in `LET` bodies too: the
    /// functions a local of the definition must not hide.
    pub(super) fn calls_in(&self, body: &Expr) -> HashSet<String> {
        let spec = self.spec();
        let mut called = HashSet::new();
        visit_calls(spec, body, &mut |call, _| {
            if let ExprKind::Call {
                def,
                scope: Scope::Global,
                ..
            } = &call.kind
                && self.is_user(*def)
            {
                let _new = called.insert(snake(spec.def(*def).name.as_str()));
            }
        });
        called
    }
}

/// The functions the arms of `body` become when it is a `CASE` on a tag, the body of the
/// function `name`: no parameter or local of `name` takes one of their names.
fn arm_names(name: &str, body: &Expr) -> HashSet<String> {
    let ExprKind::Case { arms, .. } = &body.kind else {
        return HashSet::new();
    };
    arms.iter()
        .filter_map(|(cond, _)| tag_of(cond))
        .map(|(_, tag)| format!("{name}_{}", snake(&variant_name(&tag))))
        .collect()
}
