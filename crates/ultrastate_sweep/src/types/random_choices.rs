// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The random choices an actor offers.

use crate::{HashableHashMap, Id, Rewrite, RewritePlan};

/// The random choices an actor offers, by key: each choice is a next action
/// of the model.
#[derive(Clone, Debug, Hash, Eq, PartialEq)]
pub struct RandomChoices<Random> {
    map: HashableHashMap<String, Vec<Random>>,
}

impl<Random> RandomChoices<Random> {
    /// Offers `choices` under `key`, replacing those offered before.
    pub fn insert(&mut self, key: String, choices: Vec<Random>) {
        let _: Option<Vec<Random>> = self.map.insert(key, choices);
    }

    /// Withdraws the choices under `key`, returning them.
    pub fn remove(&mut self, key: &str) -> Option<Vec<Random>> {
        self.map.remove(key)
    }

    /// Withdraws every choice.
    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// The choices by key, in no particular order.
    pub fn map(&self) -> &HashableHashMap<String, Vec<Random>> {
        &self.map
    }
}

impl<Random> Default for RandomChoices<Random> {
    fn default() -> Self {
        Self {
            map: HashableHashMap::default(),
        }
    }
}

impl<Random: Rewrite<Id>> Rewrite<Id> for RandomChoices<Random> {
    fn rewrite<S>(&self, plan: &RewritePlan<Id, S>) -> Self {
        Self {
            map: self
                .map
                .iter()
                .map(|(k, v)| (k.clone(), v.iter().map(|r| r.rewrite(plan)).collect()))
                .collect(),
        }
    }
}
