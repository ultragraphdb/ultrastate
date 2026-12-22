// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The claims of a run: which there are, and recording each as soon as it is decided.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use super::{Progress, Schedule, State};
use crate::types::rocq_gate::claim::ClaimName;
use crate::types::rocq_gate::emit;
use crate::types::rocq_gate::outcome::Outcome;
use crate::types::rocq_gate::plan::{UnitId, SAFETY};
use crate::{JobReport, Kind, ReceiptError, RocqClaim};

impl<W: Write> Schedule<'_, W> {
    /// Adds `claims`, the lemmas among what they require that the record does not know, and every
    /// unit that all of these require.
    pub(super) fn add_claims(&mut self, claims: &BTreeSet<ClaimName>) {
        let mut waiting: Vec<ClaimName> = claims.iter().cloned().collect();
        while let Some(claim) = waiting.pop() {
            if self.claims.contains_key(&claim) {
                continue;
            }
            let members = claim.members(self.plan);
            for id in &members {
                self.units.entry(id.clone()).or_default().is_probed = true;
            }
            let mut roots = members.clone();
            for id in &members {
                roots.extend(self.probe_needs(id));
            }
            for id in self.plan.closure(&roots) {
                let is_lemma = self.plan.units().get(&id).is_some_and(|unit| unit.is_lemma);
                if let (true, UnitId::Proof(name)) = (is_lemma, &id) {
                    let lemma = ClaimName::Lemma(name.clone());
                    if !lemma.is_known(self.record) {
                        waiting.push(lemma);
                    }
                }
                let _progress: &mut Progress = self.units.entry(id).or_default();
            }
            let _new = self.claims.insert(claim, members);
        }
    }

    /// Notes that the probe of `id` was accepted, and records each claim that this decides.
    pub(super) fn accepted(&mut self, id: &UnitId, report: &JobReport) -> Result<(), ReceiptError> {
        let (mut time, mut peak) = (report.time().as_secs_f64(), report.peak_mb());
        if let Some(progress) = self.units.get_mut(id) {
            progress.is_accepted = true;
            progress.state = State::Compiled;
            time += progress.time.as_secs_f64();
            peak = peak.max(progress.peak_mb);
        }
        let is_accepted = |each: &UnitId| self.units.get(each).is_some_and(|each| each.is_accepted);
        let decided: Vec<ClaimName> = self
            .claims
            .iter()
            .filter(|(_, members)| members.contains(id) && members.iter().all(is_accepted))
            .map(|(claim, _)| claim.clone())
            .collect();
        for claim in decided {
            self.record_claim(&claim)?;
            let by = match &claim {
                ClaimName::Lemma(_) => format!(" by {}", self.file(id)),
                ClaimName::Comparison | ClaimName::Theorem => String::new(),
            };
            let line = format!("  {}: proved{by}, {time:.1} s, {peak} MB\n", claim.shown());
            emit(self.out, &line)?;
            let _new = self.outcomes.insert(claim, Outcome::Proved);
        }
        Ok(())
    }

    /// Ends each open claim that `id` decides with `outcome`.
    pub(super) fn refuse(&mut self, id: &UnitId, outcome: &Outcome) -> Result<(), ReceiptError> {
        let claims: Vec<ClaimName> = self
            .claims
            .iter()
            .filter(|(claim, members)| members.contains(id) && !self.outcomes.contains_key(claim))
            .map(|(claim, _)| claim.clone())
            .collect();
        for claim in claims {
            let file = self.file(id);
            emit(
                self.out,
                &format!("  {} ({file}): {outcome}\n", claim.shown()),
            )?;
            let _new = self.outcomes.insert(claim, outcome.clone());
        }
        Ok(())
    }

    /// Ends each claim that no job decided: its files wait for each other.
    pub(in crate::types::rocq_gate) fn close(&mut self) -> Result<(), ReceiptError> {
        let open: Vec<UnitId> = self
            .units
            .iter()
            .filter(|(_, each)| matches!(each.state, State::Waiting))
            .map(|(id, _)| id.clone())
            .collect();
        let why = Outcome::NotTried("files that it needs require each other".to_owned());
        for id in open {
            self.refuse(&id, &why)?;
        }
        Ok(())
    }

    /// Writes `claim` to the record, resting on the files that were compiled. An error where one
    /// of them changed in the checkout since the run read it.
    fn record_claim(&mut self, claim: &ClaimName) -> Result<(), ReceiptError> {
        let chosen: BTreeMap<UnitId, usize> = self
            .units
            .iter()
            .map(|(id, each)| (id.clone(), each.at))
            .collect();
        let mut files = BTreeSet::new();
        for id in claim.members(self.plan) {
            files.extend(self.plan.rests_on(&id, &chosen));
        }
        let claim = match claim {
            ClaimName::Lemma(name) => {
                let id = UnitId::Proof(name.clone());
                RocqClaim::lemma(name, &self.file(&id), files)?
            }
            ClaimName::Theorem => {
                let id = UnitId::Proof(SAFETY.to_owned());
                RocqClaim::theorem("safety", &self.file(&id), files)?
            }
            ClaimName::Comparison => {
                let sources = self.plan.compared();
                let sources = sources
                    .iter()
                    .map(|line| (line.kind(), line.name().to_owned()));
                let files = files.into_iter().map(|file| (Kind::Proof, file));
                let counts = self.counts.clone().into_iter().collect();
                RocqClaim::comparison(counts, sources.chain(files))?
            }
        };
        let pending = self.record.pending(claim)?;
        for (key, read) in self.plan.read_values() {
            if pending.values().get(&key).is_some_and(|now| *now != read) {
                let why = format!("{} changed while Rocq ran: run the gate again", key.1);
                return Err(ReceiptError::invalid(why));
            }
        }
        self.record.accept(pending)
    }
}
