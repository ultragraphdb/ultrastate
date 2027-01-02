// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Cluster and covering-search directives parsed from `rocq/core.txt`.

use std::collections::BTreeSet;

use crate::RustGenError;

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
    /// Refused mode (`still invariant <Name>`), retained so gates can reject it explicitly.
    Invariant(String),
}

/// Validated Stage 2 cluster and covering-search directives from `rocq/core.txt`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClusterDirectives {
    cluster_name: Option<String>,
    set_vars: Vec<String>,
    search_mode: Option<SearchMode>,
    covered: Vec<String>,
    still_mode: Option<StillMode>,
}

impl ClusterDirectives {
    /// Cluster name declared by `cluster <Name>`, if present.
    #[must_use]
    pub fn cluster_name(&self) -> Option<&str> {
        self.cluster_name.as_deref()
    }

    /// History variables declared as sets by `set <VarName>`.
    #[must_use]
    pub fn set_vars(&self) -> &[String] {
        &self.set_vars
    }

    /// Effective search mode (`Full` when `cluster` is set without an explicit `search` line).
    #[must_use]
    pub const fn search_mode(&self) -> Option<SearchMode> {
        if self.search_mode.is_some() {
            self.search_mode
        } else if self.cluster_name.is_some() {
            Some(SearchMode::Full)
        } else {
            None
        }
    }

    /// Properties declared preserved by `covered <Property>`.
    #[must_use]
    pub fn covered(&self) -> &[String] {
        &self.covered
    }

    /// `Still` declaration (`still proved | computed | invariant <Name>`), if present.
    #[must_use]
    pub const fn still_mode(&self) -> Option<&StillMode> {
        self.still_mode.as_ref()
    }

    /// Checks covering-search semantic rules against `Spec.v` and `Exec.v`.
    ///
    /// # Errors
    /// Returns [`RustGenError`] if `search covering` targets a single machine or a cluster without
    /// histories, uses `still invariant`, omits `still`, or names a `covered` property without
    /// `<Property>_explored` in `Exec.v`.
    pub fn validate_for_covering(
        &self,
        is_cluster: bool,
        has_history: bool,
        explored_props: &BTreeSet<String>,
    ) -> Result<(), RustGenError> {
        if self.search_mode != Some(SearchMode::Covering) {
            return Ok(());
        }
        if !is_cluster {
            return Err(RustGenError::at(
                "core.txt",
                "`search covering` requires a cluster specification",
            ));
        }
        if !has_history {
            return Err(RustGenError::at(
                "core.txt",
                "`search covering` requires a cluster with at least one history variable",
            ));
        }
        match &self.still_mode {
            None => {
                return Err(RustGenError::at(
                    "core.txt",
                    "`search covering` requires a `still proved` or `still computed` line",
                ));
            }
            Some(StillMode::Invariant(name)) => {
                return Err(RustGenError::at(
                    "core.txt",
                    format!("`still invariant {name}` is refused: covering search does not show kept states reachable"),
                ));
            }
            Some(StillMode::Proved | StillMode::Computed) => {}
        }
        for prop in &self.covered {
            if !explored_props.contains(prop) {
                return Err(RustGenError::at(
                    "core.txt",
                    format!("`covered {prop}` requires `{prop}_explored` in `Exec.v`"),
                ));
            }
        }
        Ok(())
    }

    pub(super) fn parse_directive(
        &mut self,
        head: &str,
        rest: &[&str],
        line_no: usize,
    ) -> Result<bool, RustGenError> {
        let place = format!("core.txt:{line_no}");
        match head {
            "cluster" => set_cluster_name(&mut self.cluster_name, rest, &place)?,
            "set" => push_unique_ident(&mut self.set_vars, "set", rest, &place)?,
            "search" => set_search_mode(&mut self.search_mode, rest, &place)?,
            "covered" => push_unique_ident(&mut self.covered, "covered", rest, &place)?,
            "still" => set_still_mode(&mut self.still_mode, rest, &place)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub(super) fn finalize(&self) -> Result<(), RustGenError> {
        if !self.covered.is_empty() && self.search_mode != Some(SearchMode::Covering) {
            return Err(RustGenError::at(
                "core.txt",
                "`covered` requires `search covering`",
            ));
        }
        Ok(())
    }
}

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s != "_"
        && s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '\'')
}

fn set_cluster_name(
    slot: &mut Option<String>,
    rest: &[&str],
    place: &str,
) -> Result<(), RustGenError> {
    if slot.is_some() {
        return Err(RustGenError::at(place, "duplicate `cluster` line"));
    }
    let [name] = rest else {
        return Err(RustGenError::at(
            place,
            "`cluster` expects exactly one name",
        ));
    };
    if !is_ident(name) {
        return Err(RustGenError::at(
            place,
            format!("invalid cluster name `{name}`"),
        ));
    }
    *slot = Some((*name).to_owned());
    Ok(())
}

fn push_unique_ident(
    list: &mut Vec<String>,
    directive: &str,
    rest: &[&str],
    place: &str,
) -> Result<(), RustGenError> {
    let [name] = rest else {
        return Err(RustGenError::at(
            place,
            format!("`{directive}` expects exactly one name"),
        ));
    };
    if !is_ident(name) {
        return Err(RustGenError::at(
            place,
            format!("invalid `{directive}` name `{name}`"),
        ));
    }
    if list.iter().any(|existing| existing == name) {
        return Err(RustGenError::at(
            place,
            format!("duplicate `{directive}` entry `{name}`"),
        ));
    }
    list.push((*name).to_owned());
    Ok(())
}

fn set_search_mode(
    slot: &mut Option<SearchMode>,
    rest: &[&str],
    place: &str,
) -> Result<(), RustGenError> {
    if slot.is_some() {
        return Err(RustGenError::at(place, "duplicate `search` line"));
    }
    let mode = match rest {
        ["full"] => SearchMode::Full,
        ["covering"] => SearchMode::Covering,
        _ => {
            return Err(RustGenError::at(
                place,
                "`search` expects `full` or `covering`",
            ));
        }
    };
    *slot = Some(mode);
    Ok(())
}

fn set_still_mode(
    slot: &mut Option<StillMode>,
    rest: &[&str],
    place: &str,
) -> Result<(), RustGenError> {
    if slot.is_some() {
        return Err(RustGenError::at(place, "duplicate `still` line"));
    }
    let mode = match rest {
        ["proved"] => StillMode::Proved,
        ["computed"] => StillMode::Computed,
        ["invariant", name] if is_ident(name) => StillMode::Invariant((*name).to_owned()),
        _ => {
            return Err(RustGenError::at(
                place,
                "`still` expects `proved`, `computed`, or `invariant <Name>`",
            ));
        }
    };
    *slot = Some(mode);
    Ok(())
}
