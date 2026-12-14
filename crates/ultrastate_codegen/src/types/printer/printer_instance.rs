// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind, Scope};
use tla_tools_value::Value;
use ultrastate_tla::Location;

use super::printer_case::tag_of;
use super::{Printed, Printer};
use crate::types::const_item::ConstItem;
use crate::types::const_value::ConstValue;
use crate::types::env::Env;
use crate::types::top_case::TopCase;
use crate::utils::code::{bare, unblock, uses};
use crate::utils::hoist::hoist;
use crate::utils::let_uses::visit_calls;
use crate::utils::names::{cite, snake, upper};
use crate::utils::tidy::tidy;
use crate::{FnGroup, FnItem, GenError, IntRange, RustType};

/// The definitions the crate exports: the node's step and initial state.
const PUBLIC: [&str; 2] = ["Step", "InitNode"];

impl Printer<'_> {
    /// Ensures the function for the module-level definition `def` with arguments of `tys`, and
    /// returns its Rust name and result type.
    pub(crate) fn instance(&mut self, def: DefId, tys: &[RustType]) -> Result<Printed, GenError> {
        self.instance_at(def, tys, None, None)
    }

    /// [`Printer::instance`] for a call at `call` where the context expects `want`. Where it
    /// expects a sequence struct, the function printed without an expected type serves when its
    /// result is that struct; otherwise the body is printed for the struct, as a function of its
    /// own, so that its sequence literals build the struct.
    pub(crate) fn instance_at(
        &mut self,
        def: DefId,
        tys: &[RustType],
        call: Option<Location>,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let Some((seq, name)) = want.and_then(|w| Some((w, w.seq_name()?.to_owned()))) else {
            return self.keyed(def, None, tys, call);
        };
        if !self.instances.contains_key(&(def, Some(name))) {
            match self.instances.get(&(def, None)) {
                Some((_, ty, _)) if ty == seq => return self.keyed(def, None, tys, call),
                Some(_) => {}
                None => {
                    let saved = self.checkpoint();
                    match self.keyed(def, None, tys, call.clone()) {
                        Ok(plain) if plain.1 == *seq => return Ok(plain),
                        _ => self.rollback(saved),
                    }
                }
            }
        }
        self.keyed(def, Some(seq), tys, call)
    }

    /// The function for `def` with arguments of `tys`, printed for the sequence struct `seq`
    /// when one is given. An integer parameter is printed for the hull of its first argument's
    /// values and the model's integers, or, when an intermediate leaves `i32` over that hull, for
    /// the first argument's values alone. A later argument outside the range printed for is
    /// refused, since the operator's intermediates were checked for it alone.
    fn keyed(
        &mut self,
        def: DefId,
        seq: Option<&RustType>,
        tys: &[RustType],
        call: Option<Location>,
    ) -> Result<Printed, GenError> {
        let key = (def, seq.and_then(RustType::seq_name).map(str::to_owned));
        if let Some((name, ty, params)) = self.instances.get(&key) {
            for (arg, param) in tys.iter().zip(params) {
                if let (Some(a), Some(p)) = (arg.range(), param.range())
                    && !p.contains(&a)
                {
                    return Err(GenError::Range {
                        what: format!(
                            "an argument of {name} in {}..={}, outside the {}..={} it was printed for",
                            a.lo(),
                            a.hi(),
                            p.lo(),
                            p.hi()
                        ),
                        location: call,
                    });
                }
            }
            return Ok((name.clone(), ty.clone()));
        }
        let widened: Vec<RustType> = tys.iter().map(|t| self.widened(t)).collect();
        let saved = self.checkpoint();
        let first = self.print_instance(def, &widened, seq);
        let (params, (name, ty)) = if matches!(first, Err(GenError::Range { .. })) && widened != tys
        {
            // The failed attempt may have printed callees for the wider range: drop them.
            self.rollback(saved);
            (tys.to_vec(), self.print_instance(def, tys, seq)?)
        } else {
            (widened, first?)
        };
        let _previous = self
            .instances
            .insert(key, (name.clone(), ty.clone(), params));
        Ok((name, ty))
    }

    /// `ty`, an integer widened to hold every integer of the model's domains.
    fn widened(&self, ty: &RustType) -> RustType {
        match ty.range() {
            Some(range) => RustType::Int(range.hull(&self.table.int_range())),
            None => ty.clone(),
        }
    }

    /// Prints the function of `def` with parameters of `tys`, its body printed for the sequence
    /// struct `seq` when one is given: named after `def`, with the struct's name appended.
    fn print_instance(
        &mut self,
        def: DefId,
        tys: &[RustType],
        seq: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let spec = self.spec();
        let info = spec.def(def);
        let def_name = info.name.as_str();
        let suffix = seq.and_then(RustType::seq_name);
        let name = match suffix {
            Some(strukt) => format!("{}_{}", snake(def_name), snake(strukt)),
            None => snake(def_name),
        };
        let at = self.model.module().definition_location(def);
        let DefBody::Expr(body) = &info.body else {
            return Err(GenError::unsupported(
                format!("the function definition {def_name}"),
                Some(at),
            ));
        };
        self.claim_fn(&name, &format!("the operator {def_name}"), Some(at.clone()))?;
        let saved_used = std::mem::replace(&mut self.used, arm_names(&name, body));
        let called = self.calls_in(body);
        let saved_hidden = std::mem::replace(&mut self.hidden, called);
        let names = self.param_locals(def);
        let mut env = Env::new(info.module);
        for (slot, (n, t)) in names.iter().zip(tys).enumerate() {
            env.bind(slot, n.clone(), t.clone());
        }
        let saved_top = self.top.take();
        if matches!(body.kind, ExprKind::Case { .. }) {
            self.top = Some(TopCase {
                name: name.clone(),
                def_name: def_name.to_owned(),
                params: names.iter().cloned().zip(tys.iter().cloned()).collect(),
            });
        }
        let printed = self.ex(def, body, &mut env, seq);
        self.top = saved_top;
        self.used = saved_used;
        self.hidden = saved_hidden;
        let (code, ty) = printed?;
        let fn_names: Vec<String> = self.fns.iter().map(|f| f.name().to_owned()).collect();
        let code = unblock(&bare(&tidy(&hoist(&code, &names, &fn_names))?));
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
            "/// From `{def_name}` ({}){}.\n{}{}fn {name}({}) -> {} {{\n    {code}\n}}\n",
            cite(&at),
            suffix.map(|s| format!(", as `{s}`")).unwrap_or_default(),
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
        self.fns.push(FnItem::new(&name, code, group, public));
        Ok((name, ty))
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
    fn calls_in(&self, body: &Expr) -> HashSet<String> {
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

    /// A definition without parameters whose value is an integer, as a constant: `NO_BALLOT`.
    pub(crate) fn sentinel(&mut self, def: DefId) -> Option<Printed> {
        let spec = self.spec();
        if spec.param_names.get(&def).is_some_and(|p| !p.is_empty()) {
            return None;
        }
        let tla = spec.def(def).name.as_str();
        let name = upper(tla);
        if let Some(found) = self.sentinels.iter().find(|c| c.tla == tla)
            && let ConstValue::Int(value) = found.value
        {
            return Some((name, RustType::Int(IntRange::point(value))));
        }
        let Ok(Value::Int(value)) = self.model.eval_definition(def) else {
            return None;
        };
        self.sentinels.push(ConstItem {
            name: name.clone(),
            tla: tla.to_owned(),
            value: ConstValue::Int(i64::from(value)),
            at: self.model.module().definition_location(def),
        });
        Some((name, RustType::Int(IntRange::point(i64::from(value)))))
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
        .map(|(_, tag)| format!("{name}_{}", snake(&tag)))
        .collect()
}
