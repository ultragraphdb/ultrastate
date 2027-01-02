// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Cluster and covering-search directives parsed from `rocq/core.txt`.

use crate::ReceiptError;

/// Exploration search mode declared by `search full | covering`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchMode {
    /// Exhaustive breadth-first exploration.
    Full,
    /// Rank-ordered antichain covering search.
    Covering,
}

/// How `Still` is established under `search covering`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StillMode {
    /// Every `StateOK` state is `Still` (`still proved`).
    Proved,
    /// `stillX` from `Exec.v` decides `Still` (`still computed`).
    Computed,
    /// Refused mode (`still invariant <Name>`), retained so `ClusterGate` rejects `Still` while
    /// still checking the remaining claims.
    Invariant(String),
}

/// Validated cluster directives from `rocq/core.txt`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ClusterFields {
    pub(super) cluster_name: Option<String>,
    pub(super) set_vars: Vec<String>,
    pub(super) search_mode: Option<SearchMode>,
    pub(super) covered: Vec<String>,
    pub(super) still_mode: Option<StillMode>,
}

impl ClusterFields {
    pub(super) fn parse_directive(
        &mut self,
        keyword: &str,
        rest: &str,
    ) -> Result<bool, ReceiptError> {
        let parts: Vec<&str> = rest.split_whitespace().collect();
        match keyword {
            "cluster" => set_cluster_name(&mut self.cluster_name, &parts)?,
            "set" => push_unique_ident(&mut self.set_vars, "set", &parts)?,
            "search" => set_search_mode(&mut self.search_mode, &parts)?,
            "covered" => push_unique_ident(&mut self.covered, "covered", &parts)?,
            "still" => set_still_mode(&mut self.still_mode, &parts)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub(super) fn finalize(&self) -> Result<(), ReceiptError> {
        if !self.covered.is_empty() && self.search_mode != Some(SearchMode::Covering) {
            return Err(ReceiptError::invalid(
                "core.txt `covered` requires `search covering`",
            ));
        }
        Ok(())
    }

    pub(super) const fn effective_search_mode(&self) -> Option<SearchMode> {
        if self.search_mode.is_some() {
            self.search_mode
        } else if self.cluster_name.is_some() {
            Some(SearchMode::Full)
        } else {
            None
        }
    }
}

fn is_ident(s: &str) -> bool {
    let Some(first) = s.bytes().next() else {
        return false;
    };
    s != "_"
        && (first.is_ascii_alphabetic() || first == b'_')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'\'')
}

fn set_cluster_name(slot: &mut Option<String>, parts: &[&str]) -> Result<(), ReceiptError> {
    if slot.is_some() {
        return Err(ReceiptError::invalid(
            "core.txt declares a second `cluster` line",
        ));
    }
    let [name] = parts else {
        return Err(ReceiptError::invalid(
            "core.txt `cluster` expects exactly one name",
        ));
    };
    if !is_ident(name) {
        return Err(ReceiptError::invalid(format!(
            "core.txt has invalid cluster name `{name}`"
        )));
    }
    *slot = Some((*name).to_owned());
    Ok(())
}

fn push_unique_ident(
    list: &mut Vec<String>,
    directive: &str,
    parts: &[&str],
) -> Result<(), ReceiptError> {
    let [name] = parts else {
        return Err(ReceiptError::invalid(format!(
            "core.txt `{directive}` expects exactly one name"
        )));
    };
    if !is_ident(name) {
        return Err(ReceiptError::invalid(format!(
            "core.txt has invalid `{directive}` name `{name}`"
        )));
    }
    if list.iter().any(|existing| existing == name) {
        return Err(ReceiptError::invalid(format!(
            "core.txt has duplicate `{directive}` entry `{name}`"
        )));
    }
    list.push((*name).to_owned());
    Ok(())
}

fn set_search_mode(slot: &mut Option<SearchMode>, parts: &[&str]) -> Result<(), ReceiptError> {
    if slot.is_some() {
        return Err(ReceiptError::invalid(
            "core.txt declares a second `search` line",
        ));
    }
    let mode = match parts {
        ["full"] => SearchMode::Full,
        ["covering"] => SearchMode::Covering,
        _ => {
            return Err(ReceiptError::invalid(
                "core.txt `search` expects `full` or `covering`",
            ));
        }
    };
    *slot = Some(mode);
    Ok(())
}

fn set_still_mode(slot: &mut Option<StillMode>, parts: &[&str]) -> Result<(), ReceiptError> {
    if slot.is_some() {
        return Err(ReceiptError::invalid(
            "core.txt declares a second `still` line",
        ));
    }
    let mode = match parts {
        ["proved"] => StillMode::Proved,
        ["computed"] => StillMode::Computed,
        ["invariant", name] if is_ident(name) => StillMode::Invariant((*name).to_owned()),
        _ => {
            return Err(ReceiptError::invalid(
                "core.txt `still` expects `proved`, `computed`, or `invariant <Name>`",
            ));
        }
    };
    *slot = Some(mode);
    Ok(())
}
