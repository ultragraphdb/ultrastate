// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{TlaType, Value};

use super::super::changed::{apply_error, elements};
use super::super::subject::State;
use super::super::types_of::same;
use super::writer::Writer;
use crate::RocqError;
use crate::types::ir::{Ty, UnionTy};

impl Writer<'_> {
    /// The function that decides `=` on the values of `ty`, whose type in TLA+ is `tla`; a
    /// function on its domain alone.
    pub(super) fn equality(&self, ty: &Ty, tla: &TlaType) -> Result<String, RocqError> {
        let refuse = || RocqError::new(&format!("no equality of the type {ty:?}"), None);
        Ok(match (ty, tla) {
            (Ty::Int, _) => "Z.eqb".to_owned(),
            (Ty::Bool, _) => "Bool.eqb".to_owned(),
            (Ty::Enum(name), _) => format!("{name}_eqb"),
            (Ty::Record(name), _) => {
                let schema = &self.translation.schema;
                if *name != self.node() && schema.has_function(ty) {
                    return Err(refuse());
                }
                format!("{name}_eqb")
            }
            (Ty::Union(UnionTy::Message), _) => "Message_eqb".to_owned(),
            (Ty::Tuple(types), TlaType::Tuple(tlas)) => {
                let mut parts = types
                    .iter()
                    .zip(tlas)
                    .map(|(ty, tla)| self.equality(ty, tla));
                let first = parts.next().ok_or_else(refuse)??;
                parts.try_fold(first, |all, part| {
                    Ok::<_, RocqError>(format!("(pair' {all} {})", part?))
                })?
            }
            (Ty::Seq(element), TlaType::Seq(seq)) => {
                format!("(seq' {})", self.equality(element, seq.element())?)
            }
            (Ty::Fun(_, to), TlaType::Function(function)) => {
                let keys = self.keys(function.domain())?;
                let at = self.equality(to, function.range())?;
                format!("(fun f' g' => every' (fun x' => {at} (f' x') (g' x')) {keys})")
            }
            (Ty::Subset(_), TlaType::Subset(element)) => {
                let keys = self.keys(element)?;
                format!("(fun f' g' => every' (fun x' => Bool.eqb (f' x') (g' x')) {keys})")
            }
            _ => return Err(refuse()),
        })
    }

    /// The values of `tla`, a set of integers, as a list.
    fn keys(&self, tla: &TlaType) -> Result<String, RocqError> {
        let keys = self.types.all(tla)?;
        let keys: Result<Vec<String>, RocqError> =
            keys.iter().map(|key| self.value(&Ty::Int, key)).collect();
        Ok(format!("[{}]", keys?.join("; ")))
    }

    /// Whether `a` and `b`, values of a variable of the type `ty`, are the same: a set by its
    /// elements, a function on its domain.
    fn same(
        &self,
        ty: &Ty,
        tla: &TlaType,
        a: &str,
        b: &str,
        depth: usize,
    ) -> Result<String, RocqError> {
        match (ty, tla) {
            (Ty::Fun(_, to), TlaType::Function(function)) => {
                let keys = self.keys(function.domain())?;
                let q = format!("q{depth}'");
                let at = |f: &str| format!("({f} {q})");
                let inner = self.same(to, function.range(), &at(a), &at(b), depth + 1)?;
                Ok(format!("every' (fun {q} => {inner}) {keys}"))
            }
            (Ty::SetOf(element), TlaType::Subset(tla)) => Ok(format!(
                "same_set' {} {a} {b}",
                self.equality(element, tla)?
            )),
            _ => Ok(format!("{} {a} {b}", self.equality(ty, tla)?)),
        }
    }

    /// The definition of `same_state'`, which decides whether two states are the same.
    pub(in crate::types::cases) fn same_state(&self) -> Result<String, RocqError> {
        let mut parts = Vec::new();
        for (variable, tla) in self.translation.variables.iter().zip(&self.types.variables) {
            let of = |state: &str| format!("({}X {state})", variable.name);
            parts.push(self.same(&variable.ty, tla, &of("a"), &of("b"), 0)?);
        }
        Ok(format!(
            "Definition same_state' (a b : StateX) : bool :=\n  {}.\n",
            all(&parts)
        ))
    }

    /// `state` as a term.
    pub(in crate::types::cases) fn state(&self, state: &State) -> Result<String, RocqError> {
        let mut parts = vec!["mkStateX".to_owned()];
        for (variable, value) in self.translation.variables.iter().zip(state.iter()) {
            parts.push(self.value(&variable.ty, value)?);
        }
        Ok(parts.join(" "))
    }

    /// `next` written as what changed from `state`, whose term is `s'`.
    pub(in crate::types::cases) fn successor(
        &self,
        state: &State,
        next: &State,
    ) -> Result<String, RocqError> {
        let mut parts = vec!["mkStateX".to_owned()];
        let each = self
            .translation
            .variables
            .iter()
            .zip(state.iter().zip(next.iter()));
        for (variable, (old, new)) in each {
            let base = format!("({}X s')", variable.name);
            parts.push(self.changed(&variable.ty, base, old, new)?);
        }
        Ok(parts.join(" "))
    }

    fn changed(
        &self,
        ty: &Ty,
        base: String,
        old: &Value,
        new: &Value,
    ) -> Result<String, RocqError> {
        if same(old, new) {
            return Ok(base);
        }
        let (old_keys, new_keys) = match ty {
            Ty::Fun(..) => (apply_error(old.domain())?, apply_error(new.domain())?),
            _ => (Value::empty_set(), Value::empty_set()),
        };
        if let Ty::Fun(_, to) = ty
            && same(&old_keys, &new_keys)
        {
            let mut text = base.clone();
            for key in elements(&new_keys)? {
                let (was, is) = (apply_error(old.apply(&key))?, apply_error(new.apply(&key))?);
                if !same(&was, &is) {
                    let key = self.value(&Ty::Int, &key)?;
                    let held = self.changed(to, format!("({base} {key})"), &was, &is)?;
                    text = format!("(put' {text} {key} {held})");
                }
            }
            return Ok(text);
        }
        if let Ty::SetOf(element) = ty
            && apply_error(old.is_subset_of(new))?
        {
            let added = elements(&apply_error(new.minus(old))?)?;
            let added: Result<Vec<String>, RocqError> =
                added.iter().map(|item| self.value(element, item)).collect();
            return Ok(format!("({base} ++ [{}])", added?.join("; ")));
        }
        self.value(ty, new)
    }
}

/// The conjunction of `parts`, each computed only where those before are true.
pub(super) fn all(parts: &[String]) -> String {
    match parts {
        [] => "true".to_owned(),
        [one] => one.clone(),
        [first, rest @ ..] => format!("if {first} then ({}) else false", all(rest)),
    }
}
