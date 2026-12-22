// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a proof consists of: its files, read once, as units to compile.

mod case_files;
mod plan_needs;
mod unit;

pub(super) use case_files::CaseFiles;
pub(super) use unit::{Candidate, Unit, UnitId};

use std::collections::BTreeMap;

use crate::types::crate_receipt::Key;
use crate::types::rocq_gate::claim::ClaimName;
use crate::types::rocq_gate::proof_list::{is_name, ProofList};
use crate::utils::hash::sha256;
use crate::{Kind, NamedLine, ReceiptError, RocqProof, RocqRecord, RocqSource, RocqSubject};

/// The unit whose file holds the theorems.
pub(super) const SAFETY: &str = "Safety";
/// The unit whose file shows that a specification written in Rocq is not empty.
pub(super) const WITNESS: &str = "Witness";

/// The units of a proof and of the library, with the bytes of each file as they are compiled.
#[derive(Clone, Debug)]
pub(super) struct Plan {
    list: ProofList,
    units: BTreeMap<UnitId, Unit>,
    /// What the cases were computed from.
    compared: Vec<NamedLine>,
}

impl Plan {
    /// The units of `record`'s proof. A lemma is known by the file that `record` names, and has
    /// that one alone; another one has the file in `hand/`, or else its attempts in the numeric
    /// order of their folders. An error for a file that no unit can be named after, or that
    /// changed since `record` was opened.
    pub(super) fn read(record: &RocqRecord) -> Result<Self, ReceiptError> {
        let proof = record.proof();
        let list = ProofList::read(&proof.folder().join(RocqProof::LIST))?;
        let mut units = BTreeMap::new();
        for path in proof.library_files()? {
            let text = bytes(&proof.library().join(&path))?;
            record.check_library(&path, &sha256(&text))?;
            let id = UnitId::Library(path.trim_end_matches(".v").to_owned());
            let _new = units.insert(id, only(Candidate::new(path, text)));
        }
        let mut attempts: BTreeMap<String, Vec<(u64, Candidate)>> = BTreeMap::new();
        for path in proof.proof_files()? {
            let name = name_of(&path)?;
            let candidate = Candidate::new(path.clone(), bytes(&proof.folder().join(&path))?);
            match RocqProof::attempt(&path) {
                Some(number) => attempts.entry(name).or_default().push((number, candidate)),
                None => {
                    let _new = units.insert(UnitId::Proof(name), only(candidate));
                }
            }
        }
        for (name, mut found) in attempts {
            found.sort_by_key(|(number, _)| *number);
            if found.first().is_some_and(|(number, _)| *number == 0) {
                found.truncate(1);
            }
            let known = known_file(record, &name);
            if let Some(at) = found.iter().position(|(_, each)| Some(&each.file) == known) {
                found = vec![found.swap_remove(at)];
            }
            let candidates = found.into_iter().map(|(_, each)| each).collect();
            let is_lemma = true;
            let _new = units.insert(
                UnitId::Proof(name),
                Unit {
                    candidates,
                    is_lemma,
                },
            );
        }
        Ok(Self {
            list,
            units,
            compared: Vec::new(),
        })
    }

    /// Adds the files of the comparison's cases.
    pub(super) fn add_cases(&mut self, cases: &CaseFiles) {
        for (name, text) in cases.files() {
            let candidate = Candidate::new(format!("{name}.v"), text.clone());
            let id = UnitId::Case(name.clone());
            let _new = self.units.insert(id, only(candidate));
        }
        self.compared = cases.sources().to_vec();
    }

    /// What the cases were computed from, with the value of each thing.
    pub(super) fn compared(&self) -> &[NamedLine] {
        &self.compared
    }

    /// The SHA-256 of each file of `rocq/` as it is compiled, and the value of each thing that
    /// the cases were computed from.
    pub(super) fn read_values(&self) -> BTreeMap<Key, String> {
        let compared = self.compared.iter();
        let mut found: BTreeMap<Key, String> = compared
            .map(|line| {
                (
                    (line.kind(), line.name().to_owned()),
                    line.value().to_owned(),
                )
            })
            .collect();
        for (id, unit) in &self.units {
            if let UnitId::Proof(_) = id {
                for each in &unit.candidates {
                    let key = (Kind::Proof, each.file.clone());
                    let _new = found.insert(key, sha256(&each.text));
                }
            }
        }
        found
    }

    /// What `proof.txt` names.
    pub(super) const fn list(&self) -> &ProofList {
        &self.list
    }

    /// The units, by their names.
    pub(super) const fn units(&self) -> &BTreeMap<UnitId, Unit> {
        &self.units
    }

    /// The name of each lemma, in order.
    pub(super) fn lemmas(&self) -> Vec<String> {
        let lemmas = self.units.iter().filter(|(_, unit)| unit.is_lemma);
        lemmas.filter_map(|(id, _)| proof_name(id)).collect()
    }

    /// The names of the invariant's conjuncts, one for each file in `out/inv/`.
    pub(super) fn conjuncts(&self) -> Vec<String> {
        let in_folder = |unit: &Unit| {
            let file = unit.candidates.first().map(|each| each.file.as_str());
            file.is_some_and(|file| file.starts_with("out/inv/"))
        };
        let found = self.units.iter().filter(|(_, unit)| in_folder(unit));
        found.filter_map(|(id, _)| proof_name(id)).collect()
    }

    /// The text of `Spec.v`; empty without the file.
    pub(super) fn spec(&self) -> String {
        let unit = self.units.get(&UnitId::Proof("Spec".to_owned()));
        let candidate = unit.and_then(|unit| unit.candidates.first());
        candidate.map_or_else(String::new, |each| {
            String::from_utf8_lossy(&each.text).into_owned()
        })
    }

    /// Whether the proof has the file of `name`.
    pub(super) fn holds(&self, name: &str) -> bool {
        self.units.contains_key(&UnitId::Proof(name.to_owned()))
    }

    /// The name of a file without which `claim` cannot be decided, where the proof lacks it.
    pub(super) fn missing(&self, claim: &ClaimName) -> Option<String> {
        let members = claim.members(self);
        let mut missing = members.iter().filter(|id| !self.units.contains_key(id));
        missing.find_map(proof_name)
    }

    /// Whether the specification is written in Rocq.
    pub(super) fn is_rocq(&self) -> bool {
        self.list.source() == RocqSource::Rocq
    }
}

/// The unit that `candidate` alone gives.
fn only(candidate: Candidate) -> Unit {
    Unit {
        candidates: vec![candidate],
        is_lemma: false,
    }
}

fn proof_name(id: &UnitId) -> Option<String> {
    match id {
        UnitId::Proof(name) => Some(name.clone()),
        UnitId::Library(_) | UnitId::Case(_) => None,
    }
}

/// The file by which `record` knows the lemma `name`.
fn known_file<'r>(record: &'r RocqRecord, name: &str) -> Option<&'r String> {
    record
        .known()
        .iter()
        .find_map(|claim| match claim.subject() {
            RocqSubject::Lemma { name: known, file } if known == name => Some(file),
            RocqSubject::Lemma { .. }
            | RocqSubject::Theorem { .. }
            | RocqSubject::Comparison(_) => None,
        })
}

/// The bytes of `file`.
pub(super) fn bytes(file: &std::path::Path) -> Result<Vec<u8>, ReceiptError> {
    std::fs::read(file).map_err(|error| ReceiptError::io(file, &error))
}

/// The name of the module in the file at `path`; an error where Rocq has no such name.
pub(super) fn name_of(path: &str) -> Result<String, ReceiptError> {
    let file = path.rsplit('/').next().unwrap_or(path);
    let name = file.strip_suffix(".v").unwrap_or(file);
    if is_name(name) {
        return Ok(name.to_owned());
    }
    let why = format!("{} `{path}` has no name of a Rocq module", Kind::Proof);
    Err(ReceiptError::invalid(why))
}
