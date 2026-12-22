// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the files of a plan require, as `rocq dep` lists it.

use std::collections::{BTreeMap, BTreeSet};

use super::{Plan, UnitId};
use crate::types::rocq_gate::build_folder::BuildFolder;

impl Plan {
    /// Takes over what `rocq dep` listed for each file laid out in `folder`: `listed` holds the
    /// files each requires directly, by the paths it was given.
    pub(in crate::types::rocq_gate) fn require(
        &mut self,
        listed: &BTreeMap<String, BTreeSet<String>>,
        folder: &BuildFolder,
    ) {
        let known: BTreeMap<String, UnitId> = self
            .units
            .keys()
            .map(|id| (folder.source(id), id.clone()))
            .collect();
        for (id, unit) in &mut self.units {
            for (at, candidate) in unit.candidates.iter_mut().enumerate() {
                let own = folder.laid_out(id, at);
                let Some(needed) = listed.get(&own) else {
                    candidate.stray = Some(format!("rocq dep lists no {}", candidate.file));
                    continue;
                };
                for file in needed {
                    match known.get(file) {
                        Some(found) => {
                            let _new = candidate.needs.insert(found.clone());
                        }
                        None => {
                            let why = format!(
                                "{} requires {file}, which is no file of the proof or the library",
                                candidate.file
                            );
                            candidate.stray = Some(why);
                        }
                    }
                }
            }
        }
    }

    /// The units that `roots` require, themselves among them, through any file that may give one.
    pub(in crate::types::rocq_gate) fn closure(
        &self,
        roots: &BTreeSet<UnitId>,
    ) -> BTreeSet<UnitId> {
        self.reached(roots, |_| None)
    }

    /// The files of `rocq/` on which the unit `root` rests: its own, and those of every unit it
    /// requires, directly or through another, each by the candidate that `chosen` gives.
    pub(in crate::types::rocq_gate) fn rests_on(
        &self,
        root: &UnitId,
        chosen: &BTreeMap<UnitId, usize>,
    ) -> BTreeSet<String> {
        let at = |id: &UnitId| Some(chosen.get(id).copied().unwrap_or_default());
        self.reached(&BTreeSet::from([root.clone()]), at)
            .iter()
            .filter(|id| matches!(id, UnitId::Proof(_)))
            .filter_map(|id| Some(self.units.get(id)?.candidates.get(at(id)?)?.file.clone()))
            .collect()
    }

    /// The units reached from `roots` through the candidate that `chosen` gives for each, or
    /// through all of them where it gives none.
    fn reached(
        &self,
        roots: &BTreeSet<UnitId>,
        chosen: impl Fn(&UnitId) -> Option<usize>,
    ) -> BTreeSet<UnitId> {
        let mut found = BTreeSet::new();
        let mut waiting: Vec<UnitId> = roots.iter().cloned().collect();
        while let Some(id) = waiting.pop() {
            let Some(unit) = self.units.get(&id) else {
                continue;
            };
            let only = chosen(&id);
            if !found.insert(id) {
                continue;
            }
            for (at, candidate) in unit.candidates.iter().enumerate() {
                if only.is_none_or(|number| number == at) {
                    waiting.extend(candidate.needs.iter().cloned());
                }
            }
        }
        found
    }
}
