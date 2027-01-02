// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The entries of a workflow's matrix.

use crate::types::checkout::{PROVE, PROVE_ROCQ};
use crate::utils::json::json_string;
use crate::utils::paths::shown;
use crate::{Checkout, ListRow, ReceiptError, Status, UsageError};

/// Which receipts a workflow's matrix holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Targets {
    /// The writing target of each receipt that is not current.
    Stale,
    /// Every receipt: by its verifying target where it is current and has one, else by its
    /// writing target; the scheduled models' always by their verifying target, which checks
    /// every model and writes the receipt.
    All,
    /// Each TLAPS proof record that is edited or stale.
    Proofs,
    /// Each Rocq proof record that is edited or stale.
    Rocq,
    /// Each Rocq core receipt that is not current.
    Cores,
    /// Each Rocq cluster receipt that is not current.
    Clusters,
}

impl Targets {
    /// The choice named `name`: `stale`, `all`, `proofs`, `rocq`, `cores` or `clusters`.
    pub fn parse(name: &str) -> Result<Self, UsageError> {
        match name {
            "stale" => Ok(Self::Stale),
            "all" => Ok(Self::All),
            "proofs" => Ok(Self::Proofs),
            "rocq" => Ok(Self::Rocq),
            "cores" => Ok(Self::Cores),
            "clusters" => Ok(Self::Clusters),
            _ => Err(UsageError::new(format!(
                "--targets takes stale, all, proofs, rocq, cores or clusters, not `{name}`"
            ))),
        }
    }
}

/// One entry of the matrix as JSON.
fn entry(name: &str, target: &str, file: &str) -> String {
    format!(
        "{{\"name\": {}, \"target\": {}, \"file\": {}}}",
        json_string(name),
        json_string(target),
        json_string(file)
    )
}

impl Checkout {
    /// The matrix of a workflow, as one line of JSON: a list of objects with the keys `name`,
    /// `target` and `file`.
    pub fn targets(&self, which: Targets) -> Result<String, ReceiptError> {
        let mut out = Vec::new();
        if which == Targets::Proofs {
            for record in self.proof_records() {
                let status = record.compare(&self.root)?.status();
                if status == Status::Edited || status == Status::Stale {
                    let file = shown(&record.file(), &self.root);
                    out.push(entry(&name_of_proof(&file), PROVE, &file));
                }
            }
        } else if which == Targets::Rocq {
            for proof in self.rocq_proofs() {
                if proof.compare()?.status() != Status::Current {
                    let file = shown(&proof.file(), &self.root);
                    out.push(entry(&name_of_proof(&file), PROVE_ROCQ, &file));
                }
            }
        } else if which == Targets::Cores {
            for core in self.core_receipts() {
                if core.compare()?.status() != Status::Current {
                    let file = shown(&core.file(), &self.root);
                    out.push(entry(&name_of_proof(&file), PROVE_ROCQ, &file));
                }
            }
        } else if which == Targets::Clusters {
            for cluster in self.cluster_receipts() {
                if cluster.compare()?.status() != Status::Current {
                    let file = shown(&cluster.file(), &self.root);
                    out.push(entry(&name_of_proof(&file), PROVE_ROCQ, &file));
                }
            }
        } else {
            for row in &self.rows {
                let current = row.compare(&self.root)?.status() == Status::Current;
                if which == Targets::All || !current {
                    out.push(entry(
                        row.name(),
                        target_of(row, current, which),
                        row.file(),
                    ));
                }
            }
        }
        Ok(format!("[{}]", out.join(", ")))
    }
}

/// The name of the matrix entry of the proof record `file`: the folders between the first one and
/// the proof's, joined by `-`.
fn name_of_proof(file: &str) -> String {
    let parts: Vec<&str> = file.split('/').collect();
    let between = parts.get(1..parts.len().saturating_sub(2));
    between.unwrap_or_default().join("-")
}

/// The target of the matrix entry of `row`, whose receipt is `current` or not.
fn target_of(row: &ListRow, current: bool, which: Targets) -> &str {
    let verify = row.verify() != ListRow::NO_TARGET
        && (current || (which == Targets::All && row.scheduled()));
    if verify {
        row.verify()
    } else {
        row.write()
    }
}
