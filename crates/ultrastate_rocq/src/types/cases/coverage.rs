// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::{BTreeMap, BTreeSet};

use super::shown::Shown;

/// What the cases of all configurations show, against which they are refused or reported.
#[derive(Debug, Default)]
pub(super) struct Coverage {
    /// For each tag of the events: whether `Step` was taken on a pair of it, and whether it was
    /// not.
    pub(super) arms: BTreeMap<String, (bool, bool)>,
    /// For each tag of the events: whether an event of it, which a node may take in a chosen state,
    /// leads to a successor in `Next`, and whether one leads to none.
    pub(super) actions: BTreeMap<String, (bool, bool)>,
    /// Each property, and each conjunct of each, by its text.
    pub(super) properties: Vec<(String, Vec<String>)>,
    pub(super) shown: Shown,
    /// The values each configuration gives each constant.
    pub(super) constants: BTreeMap<String, BTreeSet<String>>,
    /// Whether the assumptions hold at a configuration.
    pub(super) is_assumed: bool,
}

impl Coverage {
    /// The coverage of nothing yet, for the events of the tags `tags`.
    pub(super) fn new(tags: &[String]) -> Self {
        let none = || {
            tags.iter()
                .map(|tag| (tag.clone(), (false, false)))
                .collect()
        };
        Self {
            arms: none(),
            actions: none(),
            ..Self::default()
        }
    }

    /// Adds whether the arm of `tag` was taken on one pair.
    pub(super) fn arm(&mut self, tag: &str, is_taken: bool) {
        add(&mut self.arms, tag, is_taken);
    }

    /// Adds whether an event of `tag`, which a node may take in a chosen state, leads to a
    /// successor.
    pub(super) fn action(&mut self, tag: &str, is_enabled: bool) {
        add(&mut self.actions, tag, is_enabled);
    }

    /// What the cases fail to show, each as a sentence; nothing if they show all they must.
    pub(super) fn missing(&self) -> Vec<String> {
        let mut missing = Vec::new();
        let pairs = [
            ("the arm", "of Step", &self.arms),
            ("the action of events", "in Next", &self.actions),
        ];
        for (what, of, shown) in pairs {
            for (tag, (taken, not)) in shown {
                if !taken {
                    missing.push(format!("{what} {tag:?} {of} is never taken"));
                }
                if !not {
                    missing.push(format!("{what} {tag:?} {of} is never left untaken"));
                }
            }
        }
        for (place, (name, _)) in self.properties.iter().enumerate() {
            let shown = self.shown.properties.get(place).copied();
            let (is_true, is_false) = shown.unwrap_or_default();
            if !is_true {
                missing.push(format!("the property {name} is never true"));
            }
            if !is_false {
                missing.push(format!("the property {name} is never false"));
            }
        }
        for (name, values) in &self.constants {
            if values.len() < 2 {
                let one = values.iter().next().map_or("", String::as_str);
                let what = "add a configuration that gives it another";
                missing.push(format!("the constant {name} has one value, {one}: {what}"));
            }
        }
        if !self.is_assumed {
            missing.push("the assumptions hold at no configuration".to_owned());
        }
        missing
    }

    /// The conjuncts of the properties that no case shows false while the others hold.
    pub(super) fn notes(&self) -> Vec<String> {
        let mut notes = Vec::new();
        for (place, (name, conjuncts)) in self.properties.iter().enumerate() {
            let alone = self.shown.alone.get(place);
            for (at, text) in conjuncts.iter().enumerate() {
                if !alone
                    .and_then(|alone| alone.get(at))
                    .is_some_and(|shown| *shown)
                {
                    notes.push(format!(
                        "no case shows the conjunct `{text}` of {name} false by itself"
                    ));
                }
            }
        }
        notes
    }
}

fn add(shown: &mut BTreeMap<String, (bool, bool)>, tag: &str, is_so: bool) {
    let (so, not) = shown.entry(tag.to_owned()).or_default();
    *so |= is_so;
    *not |= !is_so;
}
