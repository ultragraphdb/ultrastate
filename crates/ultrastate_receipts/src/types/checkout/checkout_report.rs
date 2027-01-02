// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The report on every receipt and proof record.

use std::path::Path;

use crate::types::checkout::{PROVE, PROVE_ROCQ};
use crate::utils::paths::{join, shown};
use crate::utils::text_files::read_text;
use crate::{Checkout, CrateReceipt, Kind, ListRow, ProofRecord, ReceiptError, Status};

/// The text of the report, and one sentence for each condition that fails the comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    text: String,
    failures: Vec<String>,
}

impl Report {
    /// The report: a status line for each receipt and record with the lines below it, and the
    /// count of current receipts.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// One sentence for each failure; none when the comparison passes.
    #[must_use]
    pub fn failures(&self) -> &[String] {
        &self.failures
    }
}

/// Appends the status and the name of a file, and the `lines` below it, to `out`.
fn entry(out: &mut String, status: &str, name: &str, lines: &[String]) {
    out.push_str(&format!("{status:9}  {name}\n"));
    for line in lines {
        out.push_str(&format!("{:11}{line}\n", ""));
    }
}

/// How to make a receipt current again.
fn advice(row: &ListRow, status: Status, problems: &[String], committed: bool) -> Vec<String> {
    let core = format!("{} ", Kind::Core);
    let mut out = Vec::new();
    if committed && problems.iter().any(|problem| !problem.starts_with(&core)) {
        let again =
            "first generate its crate again, with the command in the header of its src/lib.rs";
        out.push(again.to_owned());
    }
    let again = match status {
        Status::Edited => "restore it, or write it again",
        Status::Stale => "write it again",
        Status::Current | Status::Missing | Status::Unchecked | Status::NoProof => "write it",
    };
    out.push(format!("{again}: make {}", row.write()));
    out
}

/// The assumptions the proofs of the example rest on, as its list gives them.
fn assumptions(example: &Path) -> Vec<String> {
    let file = join(example, format!("proof/{}", ProofRecord::LIST));
    let text = read_text(&file).unwrap_or_default();
    let lines: Vec<String> = text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    if lines.is_empty() {
        vec!["none".to_owned()]
    } else {
        lines
    }
}

/// What the proof of the example says of the crate of `receipt`.
fn proof_lines(
    receipt: &CrateReceipt,
    status: Status,
    record: &ProofRecord,
    of_record: Status,
) -> Result<Vec<String>, ReceiptError> {
    if let Some(why) = receipt.proof_of(status, &record.file(), of_record)? {
        return Ok(vec![why]);
    }
    let constants = receipt.constants()?.unwrap_or_default();
    let mut lines = vec![
        "proved, if the constants meet the assumptions of the proof:".to_owned(),
        format!("  constants:   {constants}"),
    ];
    lines.extend(
        assumptions(record.example())
            .into_iter()
            .map(|line| format!("  assumption:  {line}")),
    );
    Ok(lines)
}

impl Checkout {
    /// The state of every receipt and proof record, and the failures among them.
    pub fn report(&self) -> Result<Report, ReceiptError> {
        let mut failures = self.list_problems()?;
        let records = self.proof_records();
        let mut statuses = Vec::new();
        for record in &records {
            statuses.push(record.compare(&self.root)?);
        }
        let (mut text, mut count) = (String::new(), 0);
        for row in &self.rows {
            let file = join(&self.root, row.file());
            let comparison = row.compare(&self.root)?;
            let (status, problems) = (comparison.status(), comparison.problems());
            let committed = row.committed(&self.root);
            let mut lines = problems.to_vec();
            if !committed && !row.scheduled() {
                lines.push("its core is not committed, and not compared".to_owned());
            }
            if status == Status::Current {
                count += 1;
            } else {
                let stale = if status == Status::Stale {
                    problems
                } else {
                    &[]
                };
                lines.extend(advice(row, status, stale, committed));
                if status == Status::Edited || row.fails() {
                    failures.push(format!("{} is {status}: make {}", row.file(), row.write()));
                }
            }
            let below = records
                .iter()
                .zip(&statuses)
                .find(|(record, _)| file.starts_with(record.example()) && file != record.example());
            let is_receipt = row.file().ends_with(CrateReceipt::KINDS[0]);
            if let (Some((record, of_record)), true) = (below, is_receipt) {
                let receipt = CrateReceipt::new(&file);
                lines.extend(proof_lines(&receipt, status, record, of_record.status())?);
            }
            entry(&mut text, status.as_str(), row.file(), &lines);
        }
        text.push('\n');
        report_proofs(&records, &statuses, &self.root, &mut text, &mut failures);
        self.report_rocq(&mut text, &mut failures)?;
        self.report_cores(&mut text, &mut failures)?;
        self.report_clusters(&mut text, &mut failures)?;
        text.push_str(&format!(
            "\n{count} of {} receipts are current\n",
            self.rows.len()
        ));
        Ok(Report { text, failures })
    }

    /// Appends the state of every Rocq proof record to `text`: below a current one what it
    /// proves, below another what differs. One that is not current goes to `failures`.
    fn report_rocq(
        &self,
        text: &mut String,
        failures: &mut Vec<String>,
    ) -> Result<(), ReceiptError> {
        for proof in self.rocq_proofs() {
            let name = shown(&proof.file(), &self.root);
            let comparison = proof.compare()?;
            let status = comparison.status();
            let mut lines = comparison.problems().to_vec();
            if status == Status::Current {
                lines.push(proof.summary()?);
            } else {
                lines.push(format!("check the proof again: make {PROVE_ROCQ}"));
                failures.push(format!("{name} is {status}: make {PROVE_ROCQ}"));
            }
            entry(text, status.as_str(), &name, &lines);
        }
        Ok(())
    }

    /// Appends the state of every Rocq core receipt to `text`: below a current one its summary,
    /// below another what differs. One that is not current goes to `failures`.
    fn report_cores(
        &self,
        text: &mut String,
        failures: &mut Vec<String>,
    ) -> Result<(), ReceiptError> {
        for core in self.core_receipts() {
            let name = shown(&core.file(), &self.root);
            let comparison = core.compare()?;
            let status = comparison.status();
            let mut lines = comparison.problems().to_vec();
            if status == Status::Current {
                lines.push(core.summary()?);
            } else {
                lines.push(format!("check the core again: make {PROVE_ROCQ}"));
                failures.push(format!("{name} is {status}: make {PROVE_ROCQ}"));
            }
            entry(text, status.as_str(), &name, &lines);
        }
        Ok(())
    }

    /// Appends the state of every Rocq cluster receipt to `text`: below a current one its summary,
    /// below another what differs. One that is not current goes to `failures`.
    fn report_clusters(
        &self,
        text: &mut String,
        failures: &mut Vec<String>,
    ) -> Result<(), ReceiptError> {
        for cluster in self.cluster_receipts() {
            let name = shown(&cluster.file(), &self.root);
            let comparison = cluster.compare()?;
            let status = comparison.status();
            let mut lines = comparison.problems().to_vec();
            if status == Status::Current {
                lines.push(cluster.summary()?);
            } else {
                lines.push(format!("check the cluster again: make {PROVE_ROCQ}"));
                failures.push(format!("{name} is {status}: make {PROVE_ROCQ}"));
            }
            entry(text, status.as_str(), &name, &lines);
        }
        Ok(())
    }
}

/// Appends the state of every TLAPS proof record to `text` and pushes non-current ones to
/// `failures`.
fn report_proofs(
    records: &[ProofRecord],
    statuses: &[crate::Comparison],
    root: &Path,
    text: &mut String,
    failures: &mut Vec<String>,
) {
    for (record, comparison) in records.iter().zip(statuses) {
        let name = shown(&record.file(), root);
        let status = comparison.status();
        match status {
            Status::NoProof => entry(text, "no proof", &shown(record.example(), root), &[]),
            Status::Unchecked => {
                let line = format!("proof not checked; write its first record: make {PROVE}");
                entry(text, status.as_str(), &name, &[line]);
            }
            Status::Current => entry(text, status.as_str(), &name, &[]),
            Status::Edited | Status::Stale | Status::Missing => {
                let mut lines = comparison.problems().to_vec();
                lines.push(format!("check the proof again: make {PROVE}"));
                entry(text, status.as_str(), &name, &lines);
                failures.push(format!("{name} is {status}: make {PROVE}"));
            }
        }
    }
}
