// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::DefId;
use tla_tools_value::Value;

use super::printer_function::PUBLIC;
use super::{InstanceKey, Printed, Printer};
use crate::types::const_item::ConstItem;
use crate::types::const_value::ConstValue;
use crate::utils::code::rename;
use crate::utils::names::{snake, upper};
use crate::{FnItem, GenError, IntRange, RustType};

impl Printer<'_> {
    /// Ensures the function for the module-level definition `def` with arguments of `tys`, and
    /// returns its Rust name and result type.
    pub(crate) fn instance(&mut self, def: DefId, tys: &[RustType]) -> Result<Printed, GenError> {
        self.instance_at(def, tys, None)
    }

    /// [`Printer::instance`] for a call where the context expects `want`. Where it
    /// expects a sequence struct or a bitset struct, the function printed without an expected
    /// type serves when its result is that struct; otherwise the body is printed for the struct,
    /// as a function of its own, so that its sequence literals and set maps build the struct.
    pub(crate) fn instance_at(
        &mut self,
        def: DefId,
        tys: &[RustType],
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let Some((seq, name)) = want.and_then(|w| Some((w, w.built_name()?.to_owned()))) else {
            return self.keyed(def, None, tys);
        };
        if self.found(&(def, Some(name)), tys).is_none() {
            match self.found(&(def, None), tys) {
                Some((_, ty)) if ty.built_name() == seq.built_name() => {
                    return self.keyed(def, None, tys);
                }
                Some(_) => {}
                None => {
                    let saved = self.checkpoint();
                    match self.keyed(def, None, tys) {
                        Ok(plain) if plain.1.built_name() == seq.built_name() => return Ok(plain),
                        _ => self.rollback(saved),
                    }
                }
            }
        }
        self.keyed(def, Some(seq), tys)
    }

    /// The function for `def` with arguments of `tys`, printed for the sequence struct or bitset
    /// struct `seq` when one is given: the first instance whose parameters take `tys`, or else a
    /// new one.
    /// A new instance's integer parameter is printed for the hull of its argument's values and
    /// the model's integers, or, when the body is not translated over that hull, for its
    /// argument's values alone: an intermediate may leave `i32`, or a set may hold a value
    /// outside a bitset's. A new instance whose code is that of an earlier one, its name
    /// aside, shares the earlier one's function, with the result type of its own parameters:
    /// equal code computes equal results, and the new instance's ranges were checked for it.
    fn keyed(
        &mut self,
        def: DefId,
        seq: Option<&RustType>,
        tys: &[RustType],
    ) -> Result<Printed, GenError> {
        let key = (def, seq.and_then(RustType::built_name).map(str::to_owned));
        if let Some(found) = self.found(&key, tys) {
            return Ok(found);
        }
        let name = self.instance_name(def, &key);
        let widened: Vec<RustType> = tys.iter().map(|t| self.widened(t)).collect();
        let saved = self.checkpoint();
        let first = self.print_instance(def, &widened, seq, &name);
        let (params, ty) = if first.is_err() && widened != tys {
            // The failed attempt may have printed callees for the wider range: drop them.
            self.rollback(saved);
            (tys.to_vec(), self.print_instance(def, tys, seq, &name)?)
        } else {
            (widened, first?)
        };
        // The obligations prove what these two return to be of its declared type.
        let ty = if PUBLIC.contains(&self.spec().def(def).name.as_str()) {
            ty.declared()
        } else {
            ty
        };
        // Code equal to an earlier instance's calls no function printed since: only the new
        // function goes. The types it noted stay, as a bitset's width for its wider range.
        let name = match self.same_code(&key, &name) {
            Some(earlier) => {
                self.fns.retain(|f| f.name() != name);
                earlier
            }
            None => name,
        };
        self.instances
            .entry(key)
            .or_default()
            .push((name.clone(), ty.clone(), params));
        Ok((name, ty))
    }

    /// The name and result type of the first instance of `key` whose parameters take arguments
    /// of `tys`: each argument's type merges into its parameter's unchanged, as an integer
    /// range inside the parameter's does.
    fn found(&self, key: &InstanceKey, tys: &[RustType]) -> Option<Printed> {
        let takes = |params: &[RustType]| {
            params.len() == tys.len()
                && params
                    .iter()
                    .zip(tys)
                    .all(|(p, a)| p.merge(a).is_ok_and(|m| m == *p))
        };
        self.instances
            .get(key)?
            .iter()
            .find(|(_, _, params)| takes(params))
            .map(|(name, ty, _)| (name.clone(), ty.clone()))
    }

    /// The name of a new instance of `key` for `def`: named after `def`, with the name of the
    /// expected sequence or bitset struct appended; the first instance takes it, a later one
    /// adds `_2`, `_3`, ..., the first no function takes.
    fn instance_name(&self, def: DefId, key: &InstanceKey) -> String {
        let base = match &key.1 {
            Some(strukt) => format!(
                "{}_{}",
                snake(self.spec().def(def).name.as_str()),
                snake(strukt)
            ),
            None => snake(self.spec().def(def).name.as_str()),
        };
        let printed = self.instances.get(key).is_some_and(|list| !list.is_empty());
        if !printed {
            return base;
        }
        // Of these `fns.len() + 1` names one is free.
        let taken = |name: &str| self.fns.iter().any(|f| f.name() == name);
        (2..=self.fns.len() + 2)
            .map(|k| format!("{base}_{k}"))
            .find(|name| !taken(name))
            .unwrap_or(base)
    }

    /// The function of an earlier instance of `key` whose code is that of the function `name`
    /// just printed, the names aside.
    fn same_code(&self, key: &InstanceKey, name: &str) -> Option<String> {
        let code = |n: &str| self.fns.iter().find(|f| f.name() == n).map(FnItem::code);
        let new = code(name)?;
        let earlier = self.instances.get(key)?;
        earlier
            .iter()
            .map(|(n, _, _)| n)
            .find(|n| code(n).is_some_and(|c| rename(new, name, n) == c))
            .cloned()
    }

    /// `ty`, an integer widened to hold every integer of the model's domains.
    fn widened(&self, ty: &RustType) -> RustType {
        match ty.range() {
            Some(range) => RustType::Int(range.hull(&self.table.int_range())),
            None => ty.clone(),
        }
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
