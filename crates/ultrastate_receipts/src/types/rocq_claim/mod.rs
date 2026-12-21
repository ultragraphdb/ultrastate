// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One claim of a Rocq proof record: what was accepted, and the files it rests on.

mod rocq_claim_display;
mod rocq_claim_parse;

use std::collections::BTreeSet;

use crate::types::crate_receipt::Key;
use crate::{Kind, ReceiptError, RocqProof, RocqSource, RocqSubject};

/// What Rocq accepted, with each file it rests on besides those that count for every claim: the
/// shared library, the version of Rocq, the listed axioms and the list of refused errors.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RocqClaim {
    subject: RocqSubject,
    rests_on: BTreeSet<Key>,
}

impl RocqClaim {
    /// The files of `rocq/` that every comparison rests on.
    pub const COMPARED: [&'static str; 3] = ["out/Exec.v", "out/Spec.v", RocqProof::LIST];

    /// The claim that the translation agrees with the specification on `cases`, how many of each
    /// kind. It rests on [`Self::COMPARED`] and on `rests_on`: the modules of the specification,
    /// the configurations, and further files of `rocq/` as [`Kind::Proof`]. An error without a
    /// case, for a thing of another kind, or for a name no record can hold.
    pub fn comparison(
        cases: Vec<(String, u64)>,
        rests_on: impl IntoIterator<Item = Key>,
    ) -> Result<Self, ReceiptError> {
        if cases.is_empty() {
            return Err(ReceiptError::invalid("a comparison names its cases"));
        }
        for (name, _) in &cases {
            check_name(name)?;
        }
        let mut keys = proof_keys(Self::COMPARED.map(str::to_owned));
        keys.extend(rests_on);
        Self::checked(RocqSubject::Comparison(cases), keys)
    }

    /// The claim that Rocq accepted the lemma `name` in `file`, a path from `rocq/`, which rests
    /// on the files `rests_on` of `rocq/`: every one it requires, directly or through another.
    pub fn lemma(
        name: &str,
        file: &str,
        rests_on: impl IntoIterator<Item = String>,
    ) -> Result<Self, ReceiptError> {
        let (name, file) = (name.to_owned(), file.to_owned());
        Self::proved(RocqSubject::Lemma { name, file }, rests_on)
    }

    /// The claim that Rocq accepted the theorem `name` in `file`, which rests on the files
    /// `rests_on`, named as those of [`Self::lemma`].
    pub fn theorem(
        name: &str,
        file: &str,
        rests_on: impl IntoIterator<Item = String>,
    ) -> Result<Self, ReceiptError> {
        let (name, file) = (name.to_owned(), file.to_owned());
        Self::proved(RocqSubject::Theorem { name, file }, rests_on)
    }

    /// The claim of a lemma or the theorem, which rests on its own file and `rests_on`.
    fn proved(
        subject: RocqSubject,
        rests_on: impl IntoIterator<Item = String>,
    ) -> Result<Self, ReceiptError> {
        if let RocqSubject::Lemma { name, .. } | RocqSubject::Theorem { name, .. } = &subject {
            check_name(name)?;
        }
        let mut keys = proof_keys(rests_on);
        keys.extend(subject.file().map(|file| (Kind::Proof, file.to_owned())));
        Self::checked(subject, keys)
    }

    /// The claim on `subject` that rests on `rests_on`; an error for a thing no claim names.
    fn checked(subject: RocqSubject, rests_on: BTreeSet<Key>) -> Result<Self, ReceiptError> {
        for (kind, name) in &rests_on {
            if !matches!(kind, Kind::Configuration | Kind::Module | Kind::Proof) {
                let why = format!("a claim names no {kind}: `{name}`");
                return Err(ReceiptError::invalid(why));
            }
            check_path(name)?;
        }
        Ok(Self { subject, rests_on })
    }

    /// What the claim is about.
    #[must_use]
    pub const fn subject(&self) -> &RocqSubject {
        &self.subject
    }

    /// The files the claim names, the one that proved it among them.
    #[must_use]
    pub const fn rests_on(&self) -> &BTreeSet<Key> {
        &self.rests_on
    }

    /// Whether a change of `key` makes the claim unknown, in a proof about `source`: a file it
    /// names, or a thing that counts for every claim. The version of tla-rs counts for the
    /// comparison alone, and the `proof.txt` of a specification written in Rocq, which lists the
    /// properties, for the theorem.
    #[must_use]
    pub fn concerns(&self, key: &Key, source: RocqSource) -> bool {
        match key.0 {
            Kind::Library | Kind::Axioms | Kind::RefusedErrors => true,
            Kind::Version if key.1 == "tla-rs" => {
                matches!(self.subject, RocqSubject::Comparison(_))
            }
            Kind::Version => true,
            Kind::Configuration | Kind::Module | Kind::Core | Kind::Proof | Kind::Row => {
                let listed = source == RocqSource::Rocq
                    && key.1 == RocqProof::LIST
                    && matches!(self.subject, RocqSubject::Theorem { .. });
                listed || self.rests_on.contains(key)
            }
        }
    }
}

/// The keys of the files `names` of `rocq/`.
fn proof_keys(names: impl IntoIterator<Item = String>) -> BTreeSet<Key> {
    names.into_iter().map(|name| (Kind::Proof, name)).collect()
}

/// An error unless a record can hold `name` between backticks.
fn check_name(name: &str) -> Result<(), ReceiptError> {
    if name.is_empty() || name.chars().any(|c| c == '`' || c.is_control()) {
        let why = format!("a record cannot name `{}`", name.escape_debug());
        return Err(ReceiptError::invalid(why));
    }
    Ok(())
}

/// An error unless `path` is a name a record can hold and leads to a file below its folder.
fn check_path(path: &str) -> Result<(), ReceiptError> {
    check_name(path)?;
    if path.split('/').any(|part| matches!(part, "" | "." | "..")) {
        let why = format!("`{path}` is no path below its folder");
        return Err(ReceiptError::invalid(why));
    }
    Ok(())
}
