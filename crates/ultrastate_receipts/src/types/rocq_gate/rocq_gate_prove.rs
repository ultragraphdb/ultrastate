// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Deciding the claims of one proof.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;

use super::build_folder::BuildFolder;
use super::plan::{CaseFiles, Plan, SAFETY};
use super::rocq_tool::RocqTool;
use super::schedule::Schedule;
use super::{dependencies, emit, probe, ClaimName, Outcome, Proved, RocqGate};
use crate::utils::paths::shown;
use crate::utils::pins::rocq_pin;
use crate::utils::text_files::read_text;
use crate::{ReceiptError, RocqProof, RocqRecord, RocqSource, Runner};

/// The outcomes that need no run, and the claims to decide.
type Asked = (BTreeMap<ClaimName, Outcome>, BTreeSet<ClaimName>);

impl RocqGate {
    /// Decides the claims of the proof in the folder `rocq/` of `folder`, and reports on `out`.
    pub fn prove(&self, folder: &Path, out: &mut impl Write) -> Result<Proved, ReceiptError> {
        let proof = RocqProof::new(folder, &self.root, self.library.as_deref());
        if !proof.folder().join(RocqProof::LIST).is_file() {
            let why = format!("{} holds no {}", proof.folder().display(), RocqProof::LIST);
            return Err(ReceiptError::invalid(why));
        }
        let title = shown(folder, &self.root);
        emit(
            out,
            &format!("{}\n", if title.is_empty() { "." } else { &title }),
        )?;
        let mut record = RocqRecord::open(proof)?;
        if let Some(problem) = record.problem() {
            emit(out, &format!("  the record does not count: {problem}\n"))?;
        }
        let mut plan = Plan::read(&record)?;
        let (mut outcomes, mut claims) = self.asked_for(&plan, &record)?;
        let build = BuildFolder::new(&self.build, &title);
        if claims.contains(&ClaimName::Comparison) {
            let cases = self.cases.clone().unwrap_or_else(|| build.cases());
            match CaseFiles::read(&cases, record.proof(), plan.list())? {
                Ok(cases) => plan.add_cases(&cases),
                Err(why) => {
                    let _asked = claims.remove(&ClaimName::Comparison);
                    emit(out, &format!("  the comparison: not tried: {why}\n"))?;
                    let why = Outcome::NotTried(why);
                    let _new = outcomes.insert(ClaimName::Comparison, why);
                }
            }
        }
        if !claims.is_empty() {
            outcomes.extend(self.decide(&mut plan, &mut record, &build, &claims, out)?);
        }
        let proved = Proved::new(outcomes, record.proved());
        emit(out, &report(&proved, &record, &plan))?;
        Ok(proved)
    }

    /// The outcome of each claim asked for that needs no run, and the claims to decide. An error
    /// for a name of no claim.
    fn asked_for(&self, plan: &Plan, record: &RocqRecord) -> Result<Asked, ReceiptError> {
        let mut all: BTreeSet<ClaimName> =
            plan.lemmas().into_iter().map(ClaimName::Lemma).collect();
        all.extend([ClaimName::Theorem]);
        if record.source() == RocqSource::Tla {
            all.extend([ClaimName::Comparison]);
        }
        let only: BTreeSet<ClaimName> = self.only.iter().map(|name| ClaimName::of(name)).collect();
        if let Some(unknown) = only.iter().find(|claim| !all.contains(claim)) {
            let why = format!(
                "--only: the proof has no {}",
                unknown.shown().trim_start_matches("the ")
            );
            return Err(ReceiptError::invalid(why));
        }
        let asked = if only.is_empty() { all } else { only };
        let (mut outcomes, mut claims) = (BTreeMap::new(), BTreeSet::new());
        for claim in asked {
            let missing = plan.missing(&claim);
            if claim.is_known(record) {
                let _new = outcomes.insert(claim, Outcome::Known);
            } else if let Some(file) = missing {
                let _new =
                    outcomes.insert(claim, Outcome::NotTried(format!("there is no {file}.v")));
            } else {
                let _new = claims.insert(claim);
            }
        }
        Ok((outcomes, claims))
    }

    /// Runs Rocq until each of `claims` is decided, and returns how each ended.
    fn decide(
        &self,
        plan: &mut Plan,
        record: &mut RocqRecord,
        build: &BuildFolder,
        claims: &BTreeSet<ClaimName>,
        out: &mut impl Write,
    ) -> Result<BTreeMap<ClaimName, Outcome>, ReceiptError> {
        let tool = RocqTool::find(&self.rocq, &rocq_pin(&self.root)?)?;
        let axioms = probe::listed(&read_text(&self.root.join(RocqProof::AXIOMS))?);
        let _held = BuildFolder::lock(&self.build)?;
        let _wrote = record.drop_stale()?;
        let files = build.lay_out(plan)?;
        let runner = Runner::new(self.jobs, self.caps);
        let mut listed = BTreeMap::new();
        runner.run(
            vec![((), tool.requirements(build, &files))],
            |(), report| {
                let output = String::from_utf8_lossy(report.output());
                if !report.succeeded() {
                    let why = format!("rocq dep failed: {}", output.trim());
                    return Err(ReceiptError::invalid(why));
                }
                listed = dependencies::read(&output);
                Ok(Vec::new())
            },
        )?;
        plan.require(&listed, build);
        let mut schedule = Schedule::new((plan, build, &tool), record, axioms, claims, out);
        let jobs = schedule.ready()?;
        runner.run(jobs, |task, report| schedule.ended(&task, &report))?;
        schedule.close()?;
        Ok(schedule.into_outcomes())
    }
}

/// The last lines of a proof's report: how many lemmas are proved, the theorem and the comparison
/// where they are not, and what the record holds.
fn report(proved: &Proved, record: &RocqRecord, plan: &Plan) -> String {
    let lemmas = plan.lemmas();
    let all = lemmas.len();
    let lemmas = lemmas.into_iter().map(ClaimName::Lemma);
    let held = lemmas.filter(|lemma| lemma.is_known(record)).count();
    let known = proved
        .outcomes()
        .values()
        .filter(|each| **each == Outcome::Known);
    let known = known.count();
    let mut text = format!("  {held} of {all} lemmas are proved; {known} claims were known\n");
    if !plan.holds(SAFETY) {
        text.push_str("  there is no theorem: no Safety.v\n");
    }
    let summary = record.summary();
    let failed = proved
        .outcomes()
        .values()
        .filter(|each| !each.holds())
        .count();
    if failed > 0 && record.proved() {
        text.push_str(&format!(
            "  not proved: {failed} claims failed; the record holds: {summary}\n"
        ));
    } else {
        text.push_str(&format!("  {summary}\n"));
    }
    text
}
