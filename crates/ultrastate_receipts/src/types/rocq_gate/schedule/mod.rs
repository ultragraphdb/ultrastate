// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Which unit is compiled when, and what follows from how it ended.

mod progress;
mod schedule_claims;
mod schedule_probe;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use super::build_folder::BuildFolder;
use super::claim::ClaimName;
use super::outcome::Outcome;
use super::plan::{Plan, UnitId};
use super::rocq_tool::RocqTool;
use crate::{Job, JobReport, ReceiptError, RocqRecord};
use progress::{Progress, State};

/// What a job does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Task {
    /// It compiles the unit's current candidate.
    Compile(UnitId),
    /// It compiles the gate's own file on the unit.
    Probe(UnitId),
}

/// The jobs that a run hands to the runner, each with its task.
pub(super) type Jobs = Vec<(Task, Job)>;

/// One run of the gate on a proof, once something has to run.
pub(super) struct Schedule<'g, W: Write> {
    plan: &'g Plan,
    folder: &'g BuildFolder,
    tool: &'g RocqTool,
    record: &'g mut RocqRecord,
    out: &'g mut W,
    /// The axioms a proof may rest on, by their full names.
    axioms: BTreeSet<String>,
    units: BTreeMap<UnitId, Progress>,
    /// The claims to decide, each with the units whose probes decide it.
    claims: BTreeMap<ClaimName, BTreeSet<UnitId>>,
    outcomes: BTreeMap<ClaimName, Outcome>,
    /// How many cases each file of the comparison holds, by the kind of the file.
    counts: BTreeMap<String, u64>,
}

impl<'g, W: Write> Schedule<'g, W> {
    /// The run that decides `claims`, and each lemma that these require and `record` does not
    /// know. The lines of its report go to `out`.
    pub(super) fn new(
        (plan, folder, tool): (&'g Plan, &'g BuildFolder, &'g RocqTool),
        record: &'g mut RocqRecord,
        axioms: BTreeSet<String>,
        claims: &BTreeSet<ClaimName>,
        out: &'g mut W,
    ) -> Self {
        let mut run = Self {
            plan,
            folder,
            tool,
            record,
            out,
            axioms,
            units: BTreeMap::new(),
            claims: BTreeMap::new(),
            outcomes: BTreeMap::new(),
            counts: BTreeMap::new(),
        };
        run.add_claims(claims);
        run
    }

    /// How each claim ended, once no job is left.
    pub(super) fn into_outcomes(self) -> BTreeMap<ClaimName, Outcome> {
        self.outcomes
    }

    /// The jobs that can run now. A unit whose compiled file is still that of its text needs
    /// none, so that others may follow it at once.
    pub(super) fn ready(&mut self) -> Result<Jobs, ReceiptError> {
        let mut jobs = Vec::new();
        loop {
            let waiting: Vec<UnitId> = self
                .units
                .iter()
                .filter(|(_, each)| matches!(each.state, State::Waiting))
                .map(|(id, _)| id.clone())
                .collect();
            let mut has_moved = false;
            for id in waiting {
                has_moved |= self.advance(&id, &mut jobs)?;
            }
            if !has_moved {
                return Ok(jobs);
            }
        }
    }

    /// Starts the waiting unit `id` if everything it requires is compiled, or gives its candidate
    /// up if something never will be; whether it did either.
    fn advance(&mut self, id: &UnitId, jobs: &mut Jobs) -> Result<bool, ReceiptError> {
        let plan = self.plan;
        let at = self.units.get(id).map_or(0, |each| each.at);
        let Some(candidate) = plan
            .units()
            .get(id)
            .and_then(|unit| unit.candidates.get(at))
        else {
            return Ok(false);
        };
        if let Some(why) = &candidate.stray {
            self.give_up(id, Outcome::NotTried(why.clone()))?;
            return Ok(true);
        }
        let mut needs = candidate.needs.clone();
        needs.extend(self.probe_needs(id));
        for needed in &needs {
            match self.units.get(needed).map(|each| &each.state) {
                Some(State::Compiled) => {}
                Some(State::Failed) => {
                    let why = format!("{} was not accepted", self.file(needed));
                    self.give_up(id, Outcome::NotTried(why))?;
                    return Ok(true);
                }
                Some(State::Waiting | State::Running) | None => return Ok(false),
            }
        }
        let version = self.tool.version();
        let key = self
            .folder
            .key(version, id, &candidate.text, &candidate.needs)?;
        if self.folder.is_built(id, &key)? {
            jobs.extend(self.compiled(id)?);
            return Ok(true);
        }
        self.folder.place(id, &candidate.text)?;
        if let Some(progress) = self.units.get_mut(id) {
            progress.key = key;
            progress.state = State::Running;
        }
        let job = self.tool.compile(self.folder, &self.folder.source(id));
        jobs.push((Task::Compile(id.clone()), job));
        Ok(true)
    }

    /// Takes in how the job of `task` ended, and returns the jobs that can run now.
    pub(super) fn ended(&mut self, task: &Task, report: &JobReport) -> Result<Jobs, ReceiptError> {
        let mut jobs = Vec::new();
        let output = String::from_utf8_lossy(report.output());
        let failure = Outcome::of_failure(report.end(), &output);
        match task {
            Task::Compile(id) => {
                if let Some(progress) = self.units.get_mut(id) {
                    progress.time += report.time();
                    progress.peak_mb = progress.peak_mb.max(report.peak_mb());
                }
                if let Some(outcome) = failure {
                    let file = self.file(id);
                    self.folder.keep_output(&file, report.output())?;
                    self.give_up(id, outcome)?;
                } else {
                    let key = self.units.get(id).map(|each| each.key.clone());
                    self.folder.built(id, &key.unwrap_or_default())?;
                    jobs.extend(self.compiled(id)?);
                }
            }
            Task::Probe(id) => {
                let failure = failure.or_else(|| self.verdict(id, &output));
                if let Some(outcome) = failure {
                    let file = format!("probes/{}", self.file(id));
                    self.folder.keep_output(&file, report.output())?;
                    self.give_up(id, outcome)?;
                } else {
                    self.accepted(id, report)?;
                }
            }
        }
        jobs.extend(self.ready()?);
        Ok(jobs)
    }

    /// Notes that `id` is compiled: others can require it, unless it is a lemma whose probe may
    /// still refuse this file; returns its probe where it has one.
    fn compiled(&mut self, id: &UnitId) -> Result<Jobs, ReceiptError> {
        let is_lemma = self.plan.units().get(id).is_some_and(|unit| unit.is_lemma);
        let Some(progress) = self.units.get_mut(id) else {
            return Ok(Vec::new());
        };
        let is_probed = progress.is_probed;
        progress.state = if is_probed && is_lemma {
            State::Running
        } else {
            State::Compiled
        };
        if !is_probed {
            return Ok(Vec::new());
        }
        let text = match self.probe_text(id) {
            Ok(text) => text,
            Err(why) => {
                self.give_up(id, Outcome::Refused(why))?;
                return Ok(Vec::new());
            }
        };
        let probe = self.folder.probe(&probe_name(id));
        self.folder.write(&probe, text.as_bytes())?;
        let job = self.tool.compile(self.folder, &probe);
        Ok(vec![(Task::Probe(id.clone()), job)])
    }

    /// Gives the current candidate of `id` up for `outcome`: the next one is tried, or the unit
    /// has failed and the claims that it decides with it.
    fn give_up(&mut self, id: &UnitId, outcome: Outcome) -> Result<(), ReceiptError> {
        let count = self
            .plan
            .units()
            .get(id)
            .map_or(0, |unit| unit.candidates.len());
        let Some(progress) = self.units.get_mut(id) else {
            return Ok(());
        };
        progress.fail(outcome);
        if progress.at + 1 < count {
            progress.at += 1;
            progress.state = State::Waiting;
            return Ok(());
        }
        progress.state = State::Failed;
        let failure = progress.failure.clone();
        self.refuse(
            id,
            &failure.unwrap_or(Outcome::NotTried("no file".to_owned())),
        )
    }

    /// The path of the unit's current file from the folder that holds it.
    fn file(&self, id: &UnitId) -> String {
        let at = self.units.get(id).map_or(0, |each| each.at);
        let unit = self.plan.units().get(id);
        let candidate = unit.and_then(|unit| unit.candidates.get(at));
        candidate.map(|each| each.file.clone()).unwrap_or_default()
    }
}

/// The name of the gate's own file on `id`.
fn probe_name(id: &UnitId) -> String {
    match id {
        UnitId::Proof(name) => format!("Of_{name}"),
        UnitId::Case(name) => format!("Of_cases_{name}"),
        UnitId::Library(name) => format!("Of_library_{name}"),
    }
}
