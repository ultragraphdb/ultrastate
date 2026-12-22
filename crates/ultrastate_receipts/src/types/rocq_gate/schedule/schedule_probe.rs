// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the gate states of a unit, and what Rocq says of it.

use std::collections::BTreeSet;
use std::io::Write;

use super::Schedule;
use crate::types::rocq_gate::outcome::Outcome;
use crate::types::rocq_gate::plan::{CaseFiles, UnitId, SAFETY, WITNESS};
use crate::types::rocq_gate::probe::{self, Verdict};

impl<W: Write> Schedule<'_, W> {
    /// The units that the probe of `id` loads beside those that `id` requires: the statement of a
    /// lemma of a translated specification speaks of the whole invariant, that of the comparison
    /// of nothing else.
    pub(super) fn probe_needs(&self, id: &UnitId) -> BTreeSet<UnitId> {
        let is_probed = self.units.get(id).is_some_and(|each| each.is_probed);
        let is_lemma = self.plan.units().get(id).is_some_and(|unit| unit.is_lemma);
        let whole = UnitId::Proof("Inv".to_owned());
        if is_probed && is_lemma && !self.plan.is_rocq() && self.plan.holds("Inv") {
            BTreeSet::from([whole])
        } else {
            BTreeSet::new()
        }
    }

    /// The text of the probe of `id`, or why there is no statement for it.
    pub(super) fn probe_text(&self, id: &UnitId) -> Result<String, String> {
        let properties = self.plan.list().properties();
        match id {
            UnitId::Case(name) => Ok(probe::cases(name)),
            UnitId::Library(name) => Err(format!("{name} is a file of the library")),
            UnitId::Proof(name) => match name.as_str() {
                SAFETY => Ok(probe::theorems(properties)),
                WITNESS => Ok(probe::witness()),
                "Exec" => Ok(probe::equivalences(&self.plan.spec(), properties)),
                _ if self.plan.is_rocq() => Ok(probe::own_lemma(name)),
                _ => probe::lemma(name, &self.plan.spec(), &self.plan.conjuncts(), properties),
            },
        }
    }

    /// Why the `output` of the probe of `id`, which Rocq compiled, does not accept it; `None`
    /// where it does. The number of cases that a file of the comparison holds is added up.
    pub(super) fn verdict(&mut self, id: &UnitId, output: &str) -> Option<Outcome> {
        let count = match Verdict::read(output, &self.axioms) {
            Verdict::Closed(count) => count,
            Verdict::Open(axioms) => return Some(Outcome::Open(axioms)),
            Verdict::Unreadable => {
                let why = "Rocq printed no list of axioms on it".to_owned();
                return Some(Outcome::Refused(why));
            }
        };
        let UnitId::Case(name) = id else {
            return None;
        };
        let Some(count) = count.filter(|count| *count > 0) else {
            return Some(Outcome::Refused(format!("{name}.v holds no case")));
        };
        let kind = CaseFiles::kind(name).to_owned();
        *self.counts.entry(kind).or_default() += count;
        None
    }
}
