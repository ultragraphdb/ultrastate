// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::subject::Truths;

/// What some states show of the properties: whether each was true in one and false in one, and
/// whether each conjunct was false in one where the other conjuncts of its property were true.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Shown {
    pub(super) properties: Vec<(bool, bool)>,
    pub(super) alone: Vec<Vec<bool>>,
}

impl Shown {
    /// Adds what `truths` shows.
    pub(super) fn add(&mut self, truths: &Truths) {
        let count = truths.properties.len();
        self.properties.resize(count, (false, false));
        self.alone.resize(count, Vec::new());
        let each = truths.properties.iter().zip(&truths.conjuncts);
        for (place, (holds, parts)) in each.enumerate() {
            if let Some((is_true, is_false)) = self.properties.get_mut(place) {
                *is_true |= *holds;
                *is_false |= !*holds;
            }
            let Some(alone) = self.alone.get_mut(place) else {
                continue;
            };
            alone.resize(parts.len(), false);
            let false_ones = parts.iter().filter(|part| !**part).count();
            for (shown, part) in alone.iter_mut().zip(parts) {
                *shown |= !*part && false_ones == 1;
            }
        }
    }

    /// Whether every property was true and false, and every conjunct false alone.
    pub(super) fn is_complete(&self) -> bool {
        let shown = self.properties.iter().all(|(a, b)| *a && *b);
        shown && self.alone.iter().flatten().all(|alone| *alone)
    }
}
