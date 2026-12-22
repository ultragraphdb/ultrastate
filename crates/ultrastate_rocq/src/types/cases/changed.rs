// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_value::Key;
use ultrastate_tla::{Sampler, TlaType, Value};

use super::draw;
use super::types_of::{TypesOf, same};
use crate::RocqError;

/// A changed value, or `None` where the draw finds nothing to change.
type Changed = Result<Option<Value>, RocqError>;

/// Draws changed copies of values, each within its type.
pub(super) struct Changer<'a, 'm> {
    pub(super) types: &'a TypesOf<'m>,
    pub(super) rng: &'a mut Sampler,
}

impl Changer<'_, '_> {
    /// `value`, of the type `ty`, with one part changed: a field, the value at one key, one
    /// element of a set, an item of a sequence.
    pub(super) fn changed(&mut self, ty: &TlaType, value: &Value) -> Changed {
        match ty {
            TlaType::Record(record) if record.sentinel().is_none() => {
                let fields = record.fields();
                let field = fields.get(draw::place(self.rng, fields.len()));
                field.map_or(Ok(None), |field| {
                    self.changed_field(value, field.name(), field.ty())
                })
            }
            TlaType::Function(function) => {
                let keys = elements(&apply_error(value.domain())?)?;
                let Some(key) = keys.get(draw::place(self.rng, keys.len())) else {
                    return Ok(None);
                };
                self.changed_at(value, key, function.range())
            }
            TlaType::Subset(element) => self.toggled(element, value),
            TlaType::Tuple(types) => {
                let place = draw::place(self.rng, types.len());
                let key = Value::Int(i32::try_from(place + 1).unwrap_or(i32::MAX));
                let item = types.get(place);
                item.map_or(Ok(None), |item| self.changed_at(value, &key, item))
            }
            TlaType::Seq(seq) => self.changed_items(seq.element(), seq.capacity(), value),
            TlaType::Bool(_)
            | TlaType::Int(_)
            | TlaType::Enum(_)
            | TlaType::Record(_)
            | TlaType::Union(_) => self.types.other(ty, value, self.rng),
        }
    }

    /// The record `value` with its field `name`, of the type `ty`, changed.
    pub(super) fn changed_field(&mut self, value: &Value, name: &str, ty: &TlaType) -> Changed {
        self.changed_at(value, &Value::str(name), ty)
    }

    fn changed_at(&mut self, value: &Value, key: &Value, ty: &TlaType) -> Changed {
        let held = apply_error(value.apply(key))?;
        let Some(new) = self.changed(ty, &held)? else {
            return Ok(None);
        };
        with(value, key, &new).map(Some)
    }

    /// The set `value` without one of its elements, or with one more of the type `ty`.
    fn toggled(&mut self, ty: &TlaType, value: &Value) -> Changed {
        let mut items = elements(value)?;
        let is_taken_out = !items.is_empty() && self.rng.below(2) == 0;
        if is_taken_out {
            let _out = items.swap_remove(draw::place(self.rng, items.len()));
        } else {
            let Some(new) = self.types.any(ty, self.rng)? else {
                return Ok(None);
            };
            if items.iter().any(|item| same(item, &new)) {
                return Ok(None);
            }
            items.push(new);
        }
        apply_error(Value::set(items)).map(Some)
    }

    /// The sequence `value` of at most `capacity` items of the type `ty` with one item changed,
    /// without its last, or with one more.
    fn changed_items(&mut self, ty: &TlaType, capacity: usize, value: &Value) -> Changed {
        let Value::Tuple(items) = value else {
            return Ok(None);
        };
        let mut items = items.to_vec();
        match self.rng.below(3) {
            0 => {
                let place = draw::place(self.rng, items.len());
                let Some(item) = items.get_mut(place) else {
                    return Ok(None);
                };
                let Some(new) = self.changed(ty, item)? else {
                    return Ok(None);
                };
                *item = new;
            }
            1 if !items.is_empty() => {
                let _last = items.pop();
            }
            _ if items.len() < capacity => items.extend(self.types.any(ty, self.rng)?),
            _ => return Ok(None),
        }
        Ok(Some(Value::tuple(items)))
    }
}

/// `[value EXCEPT ![key] = new]`.
pub(super) fn with(value: &Value, key: &Value, new: &Value) -> Result<Value, RocqError> {
    let path = [Key::Apply(key.clone())];
    apply_error(value.except(&path, &mut |_| Ok(new.clone())))
}

/// The elements of the set `value`.
pub(super) fn elements(value: &Value) -> Result<Vec<Value>, RocqError> {
    Ok(apply_error(value.elements())?.to_vec())
}

/// The error of `tla-rs` as one of this crate.
pub(super) fn apply_error<T>(result: Result<T, tla_tools_value::Error>) -> Result<T, RocqError> {
    result.map_err(|error| RocqError::new(&error.0, None))
}
