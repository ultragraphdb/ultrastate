// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

use super::plan::{Plan, UnitId, SAFETY, WITNESS};
use crate::{RocqRecord, RocqSubject};

/// What the gate decides and the record can hold.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClaimName {
    /// The translation agrees with the TLA+ specification.
    Comparison,
    /// The lemma of this name.
    Lemma(String),
    /// Every reachable state has the properties.
    Theorem,
}

impl ClaimName {
    /// The claim that the command line names `name`: `comparison`, `theorem`, or a lemma.
    pub(super) fn of(name: &str) -> Self {
        match name {
            "comparison" => Self::Comparison,
            "theorem" => Self::Theorem,
            _ => Self::Lemma(name.to_owned()),
        }
    }

    /// The claim as a report names it.
    #[must_use]
    pub fn shown(&self) -> String {
        match self {
            Self::Comparison => "the comparison".to_owned(),
            Self::Lemma(name) => format!("lemma {name}"),
            Self::Theorem => "the theorem".to_owned(),
        }
    }

    /// Whether `record` knows the claim.
    pub(super) fn is_known(&self, record: &RocqRecord) -> bool {
        record
            .known()
            .iter()
            .any(|claim| match (self, claim.subject()) {
                (Self::Comparison, RocqSubject::Comparison(_))
                | (Self::Theorem, RocqSubject::Theorem { .. }) => true,
                (Self::Lemma(name), RocqSubject::Lemma { name: known, .. }) => name == known,
                (Self::Comparison | Self::Lemma(_) | Self::Theorem, _) => false,
            })
    }

    /// The units whose probes together decide the claim in `plan`: for the comparison `Exec.v`
    /// and each file of cases, for the theorem `Safety.v` and, where the specification is written
    /// in Rocq, `Witness.v`.
    pub(super) fn members(&self, plan: &Plan) -> BTreeSet<UnitId> {
        let proof = |name: &str| UnitId::Proof(name.to_owned());
        match self {
            Self::Comparison => {
                let cases = plan.units().keys();
                let cases = cases.filter(|id| matches!(id, UnitId::Case(_))).cloned();
                cases.chain([proof("Exec")]).collect()
            }
            Self::Lemma(name) => BTreeSet::from([proof(name)]),
            Self::Theorem if plan.is_rocq() => BTreeSet::from([proof(SAFETY), proof(WITNESS)]),
            Self::Theorem => BTreeSet::from([proof(SAFETY)]),
        }
    }
}
