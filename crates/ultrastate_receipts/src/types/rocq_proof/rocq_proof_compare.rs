// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The comparison of a Rocq proof's record with the checkout.

use crate::types::rocq_text::RocqText;
use crate::types::rocq_values::RocqValues;
use crate::{Comparison, ReceiptError, Record, RocqProof, Status};

impl RocqProof {
    /// The status of the record and one sentence for each problem: no proof without a folder
    /// `rocq/`, unchecked without a record, edited when its text does not have its own SHA-256,
    /// stale when the checkout differs from what it names or it lacks the comparison with the
    /// TLA+ specification, else current. Runs neither Rocq nor tla-rs.
    pub fn compare(&self) -> Result<Comparison, ReceiptError> {
        if !self.folder().is_dir() {
            return Ok(Comparison::new(Status::NoProof, Vec::new()));
        }
        let Some(record) = Record::read(&self.file())? else {
            return Ok(Comparison::new(Status::Unchecked, Vec::new()));
        };
        if let Some(problem) = record.edited() {
            let problems = vec![format!("{} was edited: {problem}", Self::RECORD)];
            return Ok(Comparison::new(Status::Edited, problems));
        }
        let read = RocqText::parse(&record).and_then(|text| Ok((text, RocqValues::read(self)?)));
        let (text, values) = match read {
            Ok(read) => read,
            Err(error) => return Ok(Comparison::new(Status::Stale, vec![error.to_string()])),
        };
        let differences = text.differences(&values)?;
        let source = values.source();
        let mut problems: Vec<String> = differences.values().cloned().collect();
        problems.extend(text.source_problem(source).map(str::to_owned));
        if problems.is_empty() {
            return Ok(Comparison::new(Status::Current, problems));
        }
        let known = text
            .claims()
            .iter()
            .filter(|claim| RocqText::reasons(claim, &differences, source).is_empty())
            .count();
        problems.push(format!(
            "{known} of its {} claims are still known",
            text.claims().len()
        ));
        Ok(Comparison::new(Status::Stale, problems))
    }

    /// What the record shows as proved, as a sentence of its claims, whether or not they are
    /// still known; an error for a record that is missing or cannot be read.
    pub fn summary(&self) -> Result<String, ReceiptError> {
        let Some(record) = Record::read(&self.file())? else {
            let why = format!("no record {}", self.file().display());
            return Err(ReceiptError::invalid(why));
        };
        Ok(RocqText::parse(&record)?.summary(self.source()?))
    }
}
