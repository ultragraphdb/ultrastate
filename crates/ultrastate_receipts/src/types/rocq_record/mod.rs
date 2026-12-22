// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The record of a Rocq proof as a gate reads and writes it: which claims are known, and each
//! further one added as soon as Rocq accepted it.

use std::collections::BTreeMap;

use crate::types::crate_receipt::Key;
use crate::types::rocq_text::RocqText;
use crate::types::rocq_values::RocqValues;
use crate::utils::paths::shown;
use crate::utils::text_files::write_whole;
use crate::{
    Kind, ReceiptError, Record, RocqClaim, RocqPending, RocqProof, RocqSource, RocqSubject,
};

/// The claims of a Rocq proof that are known in the checkout, and the record file that holds
/// them.
#[derive(Clone, Debug)]
pub struct RocqRecord {
    proof: RocqProof,
    values: RocqValues,
    text: RocqText,
    problem: Option<String>,
    dropped: Vec<(RocqClaim, Vec<String>)>,
    outdated: bool,
}

impl RocqRecord {
    /// The record of `proof`, compared with the checkout; without a claim where its file is
    /// missing, was edited or cannot be read. Writes nothing. An error where a claim could not be
    /// checked at all: the library, the version of Rocq, the pin of tla-rs or a list is missing,
    /// two files share a name, or a TLA+ module lies beside `source rocq`.
    pub fn open(proof: RocqProof) -> Result<Self, ReceiptError> {
        let values = RocqValues::read(&proof)?;
        let source = values.source();
        let mut problem = None;
        let (mut dropped, mut outdated) = (Vec::new(), false);
        let mut text = RocqText::new(values.shared().clone());
        if let Some(record) = Record::read(&proof.file())? {
            let read = match record.edited() {
                Some(why) => Err(ReceiptError::invalid(format!("it was edited: {why}"))),
                None => RocqText::parse(&record),
            };
            match read {
                Ok(read) => {
                    let differences = read.differences(&values)?;
                    outdated = !differences.is_empty();
                    for claim in read.claims() {
                        let reasons = RocqText::reasons(claim, &differences, source);
                        if reasons.is_empty() {
                            text.add(claim.clone(), current(&values, claim)?);
                        } else {
                            dropped.push((claim.clone(), reasons));
                        }
                    }
                }
                Err(error) => problem = Some(error.to_string()),
            }
        }
        Ok(Self {
            outdated: outdated || problem.is_some() || !dropped.is_empty(),
            proof,
            values,
            text,
            problem,
            dropped,
        })
    }

    /// The proof.
    #[must_use]
    pub const fn proof(&self) -> &RocqProof {
        &self.proof
    }

    /// What the proof is about.
    #[must_use]
    pub const fn source(&self) -> RocqSource {
        self.values.source()
    }

    /// Why no claim of the file counts: it was edited or cannot be read.
    #[must_use]
    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    /// The known claims, those accepted since among them: the comparison, the lemmas by name, the
    /// theorem.
    #[must_use]
    pub fn known(&self) -> &[RocqClaim] {
        self.text.claims()
    }

    /// The claims the file held that were not known when it was opened, each with a sentence for
    /// every reason.
    #[must_use]
    pub fn dropped(&self) -> &[(RocqClaim, Vec<String>)] {
        &self.dropped
    }

    /// Whether the known claims prove the specification: the theorem and, for a TLA+
    /// specification, the comparison.
    #[must_use]
    pub fn proved(&self) -> bool {
        self.text.proved(self.source())
    }

    /// What the known claims prove, as one sentence.
    #[must_use]
    pub fn summary(&self) -> String {
        self.text.summary(self.source())
    }

    /// An error unless the library's file `name` had the SHA-256 `value` when the record was
    /// opened.
    pub(crate) fn check_library(&self, name: &str, value: &str) -> Result<(), ReceiptError> {
        let known = self.values.shared().get(&(Kind::Library, name.to_owned()));
        if known.is_some_and(|known| known == value) {
            Ok(())
        } else {
            Err(changed(Kind::Library, name))
        }
    }

    /// Writes the known claims alone where the file holds anything else, and whether it wrote.
    /// Never creates the file.
    pub fn drop_stale(&mut self) -> Result<bool, ReceiptError> {
        if self.outdated {
            self.write()?;
        }
        Ok(std::mem::take(&mut self.outdated))
    }

    /// The `claim` with the SHA-256 of each file it rests on as it is now, to be taken before
    /// Rocq reads them. An error for a file the checkout lacks, and for a comparison where the
    /// specification is the Rocq text.
    pub fn pending(&self, claim: RocqClaim) -> Result<RocqPending, ReceiptError> {
        let compared = matches!(claim.subject(), RocqSubject::Comparison(_));
        if compared && self.source() == RocqSource::Rocq {
            let why = "the specification is the Rocq text: there is no TLA+ to compare";
            return Err(ReceiptError::invalid(why));
        }
        let mut values = current(&self.values, &claim)?;
        values.extend(self.values.shared().clone());
        Ok(RocqPending::new(claim, values))
    }

    /// Adds the claim that Rocq accepted, in the place of the one it replaces, and writes the
    /// record with every known claim, whole or not at all. An error, and nothing written, where
    /// something the claim rests on is no longer what it was when the claim became pending.
    pub fn accept(&mut self, pending: RocqPending) -> Result<(), ReceiptError> {
        let now = RocqValues::read(&self.proof)?;
        if now.source() != self.source() {
            return Err(changed(Kind::Proof, RocqProof::LIST));
        }
        let added = now
            .shared()
            .keys()
            .find(|key| !pending.values().contains_key(*key));
        if let Some((kind, name)) = added {
            return Err(changed(*kind, name));
        }
        for (key, value) in pending.values() {
            if now.value(key)?.as_ref() != Some(value) {
                return Err(changed(key.0, &key.1));
            }
        }
        let (claim, values) = pending.into_parts();
        self.text.add(claim, values);
        self.write()?;
        self.outdated = false;
        Ok(())
    }

    /// Writes the record with the known claims to `<file>.partial` and renames it.
    fn write(&self) -> Result<(), ReceiptError> {
        let title = match shown(self.proof.example(), self.proof.root()) {
            path if path.is_empty() => ".".to_owned(),
            path => path,
        };
        let shared = self.values.shared();
        let text = self.text.sealed(&title, self.source(), shared)?;
        write_whole(&self.proof.file(), text.as_bytes())
    }
}

/// The value of each file `claim` names, as it is now; an error for one the checkout lacks.
fn current(values: &RocqValues, claim: &RocqClaim) -> Result<BTreeMap<Key, String>, ReceiptError> {
    let mut found = BTreeMap::new();
    for key in claim.rests_on() {
        let Some(value) = values.value(key)? else {
            let why = format!("the checkout has no {} `{}`", key.0, key.1);
            return Err(ReceiptError::invalid(why));
        };
        let _new = found.insert(key.clone(), value);
    }
    Ok(found)
}

/// The error for a thing that changed between the start of a run and its acceptance.
fn changed(kind: Kind, name: &str) -> ReceiptError {
    ReceiptError::invalid(format!(
        "{kind} `{name}` changed while Rocq ran: the claim is not recorded"
    ))
}
