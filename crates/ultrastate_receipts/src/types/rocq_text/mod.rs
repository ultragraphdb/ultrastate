// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the text of a Rocq proof's record holds: its claims, and the value of each thing they
//! rest on.

mod rocq_text_write;

use std::collections::{BTreeMap, BTreeSet};

use crate::types::crate_receipt::Key;
use crate::types::record::differs;
use crate::types::rocq_values::RocqValues;
use crate::{Kind, ReceiptError, Record, RocqClaim, RocqProof, RocqSource, RocqSubject};

/// Why a claim of a comparison is not known in a proof without a TLA+ specification.
const NOTHING_TO_COMPARE: &str =
    "it holds a comparison, but the specification is the Rocq text: there is no TLA+ to compare";
/// Why a theorem about a specification written in Rocq is not known without that file.
const NO_WITNESS: &str =
    "its theorem rests on no `Witness.v`, which shows that the assumptions can hold and a step is taken";

/// The claims of a record in their order, and the value it names for each thing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RocqText {
    claims: Vec<RocqClaim>,
    named: BTreeMap<Key, String>,
}

impl RocqText {
    /// The text that names `named` and holds no claim.
    pub(crate) const fn new(named: BTreeMap<Key, String>) -> Self {
        let claims = Vec::new();
        Self { claims, named }
    }

    /// What `record` holds; an error for a claim it does not write as one, or a claim or a thing
    /// it holds twice.
    pub(crate) fn parse(record: &Record) -> Result<Self, ReceiptError> {
        let mut named = BTreeMap::new();
        for line in record.named() {
            let (kind, name) = (line.kind(), line.name());
            if named
                .insert((kind, name.to_owned()), line.value().to_owned())
                .is_some()
            {
                let why = format!("it names {kind} `{name}` twice");
                return Err(ReceiptError::invalid(why));
            }
        }
        let claims = RocqClaim::read_all(record.text())?;
        for (at, claim) in claims.iter().enumerate() {
            let twice = |other: &RocqClaim| other.subject().replaces(claim.subject());
            if claims[..at].iter().any(twice) {
                let why = format!("it holds two claims of one name: `{claim}`");
                return Err(ReceiptError::invalid(why));
            }
        }
        Ok(Self { claims, named })
    }

    /// The claims, in the record's order.
    pub(crate) fn claims(&self) -> &[RocqClaim] {
        &self.claims
    }

    /// Holds `claim` too, over the `values` of what it rests on, and no longer a claim it
    /// replaces or one that rests on another value of the same thing.
    pub(crate) fn add(&mut self, claim: RocqClaim, values: BTreeMap<Key, String>) {
        let named = &self.named;
        let moved: BTreeSet<&Key> = values
            .iter()
            .filter(|(key, value)| named.get(*key).is_some_and(|known| known != *value))
            .map(|(key, _)| key)
            .collect();
        self.claims.retain(|known| {
            !known.subject().replaces(claim.subject())
                && known.rests_on().iter().all(|key| !moved.contains(key))
        });
        self.claims.push(claim);
        self.claims.sort();
        self.named.extend(values);
    }

    /// A sentence for each thing whose value in the checkout is not the one named, for each that
    /// a claim rests on and the record does not name, and for each it names and no claim rests on.
    pub(crate) fn differences(
        &self,
        values: &RocqValues,
    ) -> Result<BTreeMap<Key, String>, ReceiptError> {
        let mut rested: BTreeSet<&Key> = values.shared().keys().collect();
        rested.extend(self.claims.iter().flat_map(RocqClaim::rests_on));
        let mut found = BTreeMap::new();
        for key in &rested {
            let (kind, name) = key;
            let why = match (self.named.get(*key), values.value(key)?) {
                (None, _) => format!("{kind} `{name}` is not named in the record"),
                (Some(_), None) => format!("{kind} `{name}` is not in the checkout"),
                (Some(value), Some(now)) if *value != now => differs(*kind, name, value, &now),
                (Some(_), Some(_)) => continue,
            };
            let _new = found.insert((*key).clone(), why);
        }
        for key in self.named.keys().filter(|key| !rested.contains(key)) {
            let (kind, name) = key;
            let why = if *kind == Kind::Library {
                format!("{kind} `{name}` is not in the checkout")
            } else {
                format!("it names {kind} `{name}`, on which no claim rests")
            };
            let _new = found.insert(key.clone(), why);
        }
        Ok(found)
    }

    /// Why `claim` is not known in a proof about `source`, given the `differences` of its record:
    /// those of the things that concern it; none where it is known.
    pub(crate) fn reasons(
        claim: &RocqClaim,
        differences: &BTreeMap<Key, String>,
        source: RocqSource,
    ) -> Vec<String> {
        let compared = matches!(claim.subject(), RocqSubject::Comparison(_));
        let mut found: Vec<String> = differences
            .iter()
            .filter(|(key, _)| claim.concerns(key, source))
            .map(|(_, why)| why.clone())
            .collect();
        if compared && source == RocqSource::Rocq {
            found.push(NOTHING_TO_COMPARE.to_owned());
        }
        if source == RocqSource::Rocq && lacks_witness(claim) {
            found.push(NO_WITNESS.to_owned());
        }
        found
    }

    /// Why the record cannot be current in a proof about `source`, whatever it names: it lacks
    /// the comparison with the TLA+ specification, or holds one where there is none, or its theorem
    /// about a specification written in Rocq rests on no witness.
    pub(crate) fn source_problem(&self, source: RocqSource) -> Option<&'static str> {
        match (source, self.comparison().is_some()) {
            (RocqSource::Tla, false) => Some("it holds no comparison with the TLA+ specification"),
            (RocqSource::Rocq, true) => Some(NOTHING_TO_COMPARE),
            (RocqSource::Rocq, false) if self.claims.iter().any(lacks_witness) => Some(NO_WITNESS),
            (RocqSource::Tla, true) | (RocqSource::Rocq, false) => None,
        }
    }

    /// The cases of the comparison it holds.
    fn comparison(&self) -> Option<&[(String, u64)]> {
        self.claims.iter().find_map(|claim| match claim.subject() {
            RocqSubject::Comparison(cases) => Some(cases.as_slice()),
            RocqSubject::Lemma { .. } | RocqSubject::Theorem { .. } => None,
        })
    }

    /// The name of the theorem it holds.
    fn theorem(&self) -> Option<&str> {
        self.claims.iter().find_map(|claim| match claim.subject() {
            RocqSubject::Theorem { name, .. } => Some(name.as_str()),
            RocqSubject::Comparison(_) | RocqSubject::Lemma { .. } => None,
        })
    }

    /// Whether its claims prove the specification: it holds the theorem and, for a TLA+
    /// specification, the comparison.
    pub(crate) fn proved(&self, source: RocqSource) -> bool {
        self.theorem().is_some() && self.source_problem(source).is_none()
    }
}

/// Whether `claim` is a theorem that does not rest on the file that shows its specification not to
/// be empty.
fn lacks_witness(claim: &RocqClaim) -> bool {
    let witness = (Kind::Proof, RocqProof::WITNESS.to_owned());
    matches!(claim.subject(), RocqSubject::Theorem { .. }) && !claim.rests_on().contains(&witness)
}
