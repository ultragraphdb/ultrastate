// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use ultrastate_tla::{Value, ValueKey};

use crate::RocqError;

/// Values, each held once and named by its place.
#[derive(Default)]
pub(super) struct Table {
    values: Vec<Value>,
    places: HashMap<u64, Vec<usize>>,
}

impl Table {
    /// The place of `value`, and whether it is new.
    pub(super) fn place(&mut self, value: &Value) -> Result<(usize, bool), RocqError> {
        let print = ValueKey::new(value.clone())?.fingerprint();
        let places = self.places.entry(print).or_default();
        for place in places.iter() {
            if let Some(known) = self.values.get(*place)
                && known.equals(value).unwrap_or(false)
            {
                return Ok((*place, false));
            }
        }
        let place = self.values.len();
        places.push(place);
        self.values.push(value.clone());
        Ok((place, true))
    }

    /// The place of `value`, if it is held.
    pub(super) fn find(&self, value: &Value) -> Result<Option<usize>, RocqError> {
        let print = ValueKey::new(value.clone())?.fingerprint();
        let places = self.places.get(&print).into_iter().flatten();
        let mut found = places.filter(|place| {
            let known = self.values.get(**place);
            known.is_some_and(|known| known.equals(value).unwrap_or(false))
        });
        Ok(found.next().copied())
    }

    /// The value at `place`.
    pub(super) fn value(&self, place: usize) -> Result<&Value, RocqError> {
        let value = self.values.get(place);
        value.ok_or_else(|| RocqError::new(&format!("no value {place}"), None))
    }

    pub(super) fn len(&self) -> usize {
        self.values.len()
    }
}
