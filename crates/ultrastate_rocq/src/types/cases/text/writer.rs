// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use ultrastate_tla::Value;

use super::super::changed::{apply_error, elements};
use super::super::table::Table;
use super::super::types_of::{TypesOf, same};
use crate::RocqError;
use crate::types::ir::{Ty, UnionTy};
use crate::types::translation::Translation;

/// Writes the values of one configuration as Rocq terms: each node by its name, the names that
/// were used kept for [`Writer::nodes`].
pub(in crate::types::cases) struct Writer<'a> {
    pub(in crate::types::cases) translation: &'a Translation,
    pub(in crate::types::cases) types: &'a TypesOf<'a>,
    nodes: &'a Table,
    node: String,
    used: RefCell<BTreeSet<usize>>,
}

impl<'a> Writer<'a> {
    pub(in crate::types::cases) fn new(
        translation: &'a Translation,
        types: &'a TypesOf<'a>,
        nodes: &'a Table,
    ) -> Result<Self, RocqError> {
        let variable = translation.variables.iter();
        let node = variable
            .filter(|variable| variable.name == translation.nodes)
            .find_map(|variable| {
                let Ty::Record(name) = &variable.held else {
                    return None;
                };
                Some(name.clone())
            });
        let node = node.ok_or_else(|| RocqError::new("nodes that hold no record", None))?;
        Ok(Self {
            translation,
            types,
            nodes,
            node,
            used: RefCell::new(BTreeSet::new()),
        })
    }

    /// The Rocq name of the node record.
    pub(in crate::types::cases) fn node(&self) -> &str {
        &self.node
    }

    /// The name of the node `value`, if the nodes hold it.
    pub(in crate::types::cases) fn node_name(&self, value: &Value) -> Result<String, RocqError> {
        let Some(place) = self.nodes.find(value)? else {
            return self.written(&Ty::Record(self.node.clone()), value);
        };
        let _new = self.used.borrow_mut().insert(place);
        Ok(format!("n{place}'"))
    }

    /// The definitions of the nodes named since the last call, each once.
    pub(in crate::types::cases) fn nodes(&self) -> Result<String, RocqError> {
        let used = std::mem::take(&mut *self.used.borrow_mut());
        let mut text = String::new();
        for place in used {
            let value = self.nodes.value(place)?;
            let record = self.written(&Ty::Record(self.node.clone()), value)?;
            text.push_str(&format!(
                "Definition n{place}' : {} := {record}.\n",
                self.node
            ));
        }
        Ok(text)
    }

    /// `value` of the type `ty`, in parentheses where it has parts; a node by its name.
    pub(in crate::types::cases) fn value(
        &self,
        ty: &Ty,
        value: &Value,
    ) -> Result<String, RocqError> {
        if *ty == Ty::Record(self.node.clone()) {
            return self.node_name(value);
        }
        self.written(ty, value)
    }

    fn written(&self, ty: &Ty, value: &Value) -> Result<String, RocqError> {
        let refuse = || RocqError::new(&format!("the value {value} of the type {ty:?}"), None);
        let schema = &self.translation.schema;
        match ty {
            Ty::Int => {
                let n = value.as_int().ok_or_else(refuse)?;
                Ok(if n < 0 {
                    format!("({n})")
                } else {
                    n.to_string()
                })
            }
            Ty::Bool => Ok(value.as_bool().ok_or_else(refuse)?.to_string()),
            Ty::Enum(name) => {
                let Value::Str(text) = value else {
                    return Err(refuse());
                };
                let found = schema
                    .enumeration(name)
                    .and_then(|known| known.element(text.as_str()));
                Ok(found.ok_or_else(refuse)?.to_owned())
            }
            Ty::Record(name) => {
                let record = schema.record(name).ok_or_else(refuse)?;
                let mut parts = vec![record.make.clone()];
                for field in &record.fields {
                    let held = apply_error(value.apply(&Value::str(&field.name)))?;
                    parts.push(self.value(&field.ty, &held)?);
                }
                Ok(format!("({})", parts.join(" ")))
            }
            Ty::Union(union) => self.tagged(*union, value),
            Ty::Fun(_, to) => self.function(to, value),
            Ty::Subset(_) => {
                let items = self.items(&Ty::Int, &elements(value)?)?;
                Ok(format!("(in' [{}])", items.join("; ")))
            }
            Ty::SetOf(element) => Ok(format!(
                "[{}]",
                self.items(element, &elements(value)?)?.join("; ")
            )),
            Ty::Seq(element) => {
                let Value::Tuple(items) = value else {
                    return Err(refuse());
                };
                Ok(format!("[{}]", self.items(element, items)?.join("; ")))
            }
            Ty::Tuple(types) => {
                let Value::Tuple(items) = value else {
                    return Err(refuse());
                };
                let parts = types.iter().zip(items.iter());
                let parts = parts.map(|(part, item)| self.value(part, item));
                Ok(format!(
                    "({})",
                    parts.collect::<Result<Vec<_>, _>>()?.join(", ")
                ))
            }
            Ty::Str | Ty::Out | Ty::Table(_) | Ty::Empty => Err(refuse()),
        }
    }

    fn items(&self, ty: &Ty, items: &[Value]) -> Result<Vec<String>, RocqError> {
        items.iter().map(|item| self.value(ty, item)).collect()
    }

    /// A message or an event: its constructor and its fields.
    fn tagged(&self, union: UnionTy, value: &Value) -> Result<String, RocqError> {
        let tag = apply_error(value.apply(&Value::str("tag")))?;
        let mut found = self.translation.schema.of(union);
        let constructor = found.find(|known| same(&Value::str(&known.tag), &tag));
        let constructor = constructor
            .ok_or_else(|| RocqError::new(&format!("no constructor of the tag {tag}"), None))?;
        if constructor.fields.is_empty() {
            return Ok(constructor.name.clone());
        }
        let mut parts = vec![constructor.name.clone()];
        for (name, set) in &constructor.fields {
            let held = apply_error(value.apply(&Value::str(name)))?;
            parts.push(match set.element() {
                Ty::Table(of) => {
                    self.table(&of, &held, self.types.field(&constructor.tag, name)?)?
                }
                ty => self.value(&ty, &held)?,
            });
        }
        Ok(format!("({})", parts.join(" ")))
    }

    /// A function on integers: its most frequent value, and the others at their keys.
    fn function(&self, to: &Ty, value: &Value) -> Result<String, RocqError> {
        let keys = elements(&apply_error(value.domain())?)?;
        let mut pairs = Vec::new();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for key in &keys {
            let held = self.value(to, &apply_error(value.apply(key))?)?;
            *counts.entry(held.clone()).or_default() += 1;
            pairs.push((self.value(&Ty::Int, key)?, held));
        }
        let most = counts.iter().max_by_key(|(_, count)| **count);
        let Some((most, _)) = most else {
            return Err(RocqError::new("a function with an empty domain", None));
        };
        let others: Vec<String> = pairs
            .iter()
            .filter(|(_, held)| held != most)
            .map(|(key, held)| format!("({key}, {held})"))
            .collect();
        if others.is_empty() {
            return Ok(format!("(fun _ : Z => {most})"));
        }
        Ok(format!("(at' [{}] {most})", others.join("; ")))
    }
}
