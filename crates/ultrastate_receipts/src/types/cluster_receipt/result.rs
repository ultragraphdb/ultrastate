// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Result and property status types recorded in `rocq/cluster.receipt.md`.

use std::collections::BTreeSet;
use std::fmt::{self, Display, Formatter};

use super::ClusterReceipt;
use crate::{ReceiptError, SearchMode};

/// Recorded status of one property from `rocq/proof.txt` in `rocq/cluster.receipt.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropertyStatus {
    /// Decided by `<Property>X` in `Exec.v` under `search full`.
    Explored,
    /// Declared `covered` and proved by the named lemma under `search covering`.
    CoveredBy(String),
    /// Decided by `<Property>X` in `Exec.v` but not declared `covered` under `search covering`.
    NotCovered,
    /// Absent from `Exec.v` (`<Property>X` not defined).
    NotExplored,
}

impl PropertyStatus {
    /// Parses one formatted property status string from `## Properties`.
    pub fn parse(text: &str) -> Result<Self, ReceiptError> {
        match text {
            "explored" => Ok(Self::Explored),
            "not covered" => Ok(Self::NotCovered),
            "not explored" => Ok(Self::NotExplored),
            other => {
                let Some(lemma) = other.strip_prefix("covered by ") else {
                    return Err(ReceiptError::invalid(format!(
                        "invalid property status `{other}` in {}",
                        ClusterReceipt::RECORD
                    )));
                };
                if !is_rocq_ident(lemma) {
                    return Err(ReceiptError::invalid(format!(
                        "invalid covering lemma name `{lemma}` in {}",
                        ClusterReceipt::RECORD
                    )));
                }
                Ok(Self::CoveredBy(lemma.to_owned()))
            }
        }
    }
}

impl Display for PropertyStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Explored => f.write_str("explored"),
            Self::CoveredBy(lemma) => write!(f, "covered by {lemma}"),
            Self::NotCovered => f.write_str("not covered"),
            Self::NotExplored => f.write_str("not explored"),
        }
    }
}

/// Verified cluster exploration and covering metadata written into `## Result` and `## Properties`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterResult {
    search: SearchMode,
    states_kept: u64,
    state_files: u64,
    successors: u64,
    sweep: String,
    conditions: Option<String>,
    properties: Vec<(String, PropertyStatus)>,
}

impl ClusterResult {
    /// Creates a new verified cluster result summary.
    #[must_use]
    pub const fn new(
        search: SearchMode,
        states_kept: u64,
        state_files: u64,
        successors: u64,
        sweep: String,
        conditions: Option<String>,
        properties: Vec<(String, PropertyStatus)>,
    ) -> Self {
        Self {
            search,
            states_kept,
            state_files,
            successors,
            sweep,
            conditions,
            properties,
        }
    }

    /// Search mode (`Full` or `Covering`).
    #[must_use]
    pub const fn search(&self) -> SearchMode {
        self.search
    }

    /// Number of kept states verified in Rocq.
    #[must_use]
    pub const fn states_kept(&self) -> u64 {
        self.states_kept
    }

    /// Number of `States_<k>.v` files verified.
    #[must_use]
    pub const fn state_files(&self) -> u64 {
        self.state_files
    }

    /// Total successors (steps) summed across all verified states files.
    #[must_use]
    pub const fn successors(&self) -> u64 {
        self.successors
    }

    /// First line of `sweep.txt` without elapsed wall-time (`sec=...`).
    #[must_use]
    pub fn sweep(&self) -> &str {
        &self.sweep
    }

    /// Conditions lemma (`Some("Next_covers")` for covering search, `None` for full search).
    #[must_use]
    pub fn conditions(&self) -> Option<&str> {
        self.conditions.as_deref()
    }

    /// Per-property statuses in `rocq/proof.txt` order.
    #[must_use]
    pub fn properties(&self) -> &[(String, PropertyStatus)] {
        &self.properties
    }
}

pub(super) const fn search_label(mode: SearchMode) -> &'static str {
    match mode {
        SearchMode::Full => "full",
        SearchMode::Covering => "covering",
    }
}

pub(super) fn sweep_has_sec(sweep: &str) -> bool {
    sweep.split(',').any(|tok| tok.trim().starts_with("sec="))
}

pub(super) fn validate_result(
    result: &ClusterResult,
    expected_search: SearchMode,
) -> Result<(), ReceiptError> {
    if result.search() != expected_search {
        return Err(ReceiptError::invalid(format!(
            "result Search `{}` differs from core.txt `{}`",
            search_label(result.search()),
            search_label(expected_search)
        )));
    }
    if result.states_kept() == 0 {
        return Err(ReceiptError::invalid(format!(
            "StatesKept must be at least 1 in {}",
            ClusterReceipt::RECORD
        )));
    }
    if result.state_files() == 0 {
        return Err(ReceiptError::invalid(format!(
            "StateFiles must be at least 1 in {}",
            ClusterReceipt::RECORD
        )));
    }
    let sweep = result.sweep();
    if sweep.is_empty()
        || sweep.contains('\n')
        || sweep.contains('\r')
        || sweep.contains('`')
        || sweep_has_sec(sweep)
    {
        return Err(ReceiptError::invalid(format!(
            "invalid Sweep line `{sweep}` in {}",
            ClusterReceipt::RECORD
        )));
    }
    match (result.search(), result.conditions()) {
        (SearchMode::Covering, Some("Next_covers")) | (SearchMode::Full, None) => {}
        (SearchMode::Covering, other) => {
            return Err(ReceiptError::invalid(format!(
                "covering search requires Conditions `Next_covers`, not `{other:?}`"
            )));
        }
        (SearchMode::Full, Some(other)) => {
            return Err(ReceiptError::invalid(format!(
                "full search must not declare Conditions `{other}`"
            )));
        }
    }
    let mut seen = BTreeSet::new();
    for (name, status) in result.properties() {
        if !is_rocq_ident(name) {
            return Err(ReceiptError::invalid(format!(
                "invalid property name `{name}` in {}",
                ClusterReceipt::RECORD
            )));
        }
        if !seen.insert(name.as_str()) {
            return Err(ReceiptError::invalid(format!(
                "{} lists property `{name}` twice",
                ClusterReceipt::RECORD
            )));
        }
        if let PropertyStatus::CoveredBy(lemma) = status {
            if !is_rocq_ident(lemma) {
                return Err(ReceiptError::invalid(format!(
                    "invalid covering lemma name `{lemma}` for `{name}`"
                )));
            }
        }
    }
    Ok(())
}

pub(super) fn is_rocq_ident(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '\''))
}
