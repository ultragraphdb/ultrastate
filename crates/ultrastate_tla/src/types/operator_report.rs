// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// An operator checked on its own for an abstracted arm: the fields it reads, the evaluations
/// run, and the number of distinct results, its result set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorReport {
    operator: String,
    fields: Vec<String>,
    evaluations: u64,
    results: usize,
}

impl OperatorReport {
    /// The report of `operator`, checked over `fields` in `evaluations` evaluations with
    /// `results` distinct results.
    #[must_use]
    pub fn new(operator: &str, fields: Vec<String>, evaluations: u64, results: usize) -> Self {
        Self {
            operator: operator.to_owned(),
            fields,
            evaluations,
            results,
        }
    }

    /// The operator's name.
    #[must_use]
    pub fn operator(&self) -> &str {
        &self.operator
    }

    /// The fields of `s` it reads.
    #[must_use]
    pub fn fields(&self) -> &[String] {
        &self.fields
    }

    /// The evaluations its check ran.
    #[must_use]
    pub fn evaluations(&self) -> u64 {
        self.evaluations
    }

    /// The size of its result set.
    #[must_use]
    pub fn results(&self) -> usize {
        self.results
    }
}
