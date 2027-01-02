// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Arm contract and domain-bounds validation extracted from generated lemma files.

use std::collections::{BTreeMap, BTreeSet};

use super::parse_v::{
    contains_ident_phrase, extract_field_range1, extract_field_range2, extract_lemmas,
    ExtractedLemma,
};
use crate::types::core_gate::printed_core::{split_top_arrows, CoreFieldKind, PrintedCoreSpec};

/// Bounds of a `Fun1` or `Set2D` field extracted from `Domain_read_Node` / `Step_reads_<Arm>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FieldBounds {
    Plain,
    Range1 {
        lo: String,
        hi: String,
    },
    Range2 {
        outer_lo: String,
        outer_hi: String,
        inner_lo: String,
        inner_hi: String,
    },
}

/// Gate contract for one `Step` arm, extracted exclusively from generated `--files DIR` lemmas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ArmContract {
    reads: BTreeSet<String>,
    field_bounds: BTreeMap<String, FieldBounds>,
    is_cover2: bool,
    cover_diff_fields: BTreeSet<String>,
}

impl ArmContract {
    pub(crate) fn reads(&self) -> &BTreeSet<String> {
        &self.reads
    }

    pub(crate) fn field_bounds(&self) -> &BTreeMap<String, FieldBounds> {
        &self.field_bounds
    }

    pub(crate) const fn is_cover2(&self) -> bool {
        self.is_cover2
    }

    pub(crate) fn cover_diff_fields(&self) -> &BTreeSet<String> {
        &self.cover_diff_fields
    }
}

pub(super) fn extract_domain_node_bounds(
    domain_lemmas: &[ExtractedLemma],
    spec: &PrintedCoreSpec,
) -> Result<BTreeMap<String, FieldBounds>, String> {
    let node_lemma = domain_lemmas
        .iter()
        .find(|lemma| lemma.name() == "Domain_read_Node")
        .ok_or_else(|| "generated `Domain_read.v` is missing `Domain_read_Node`".to_owned())?;
    let mut bounds = BTreeMap::new();
    for field in spec.node_fields() {
        let found = match field.kind() {
            CoreFieldKind::Plain => FieldBounds::Plain,
            CoreFieldKind::Fun1 => extract_field_range1(node_lemma.statement(), field.name())
                .ok_or_else(|| {
                    format!(
                        "could not extract 1D domain bounds for Node field `{}` from Domain_read_Node",
                        field.name()
                    )
                })?,
            CoreFieldKind::Set2D => extract_field_range2(node_lemma.statement(), field.name())
                .ok_or_else(|| {
                    format!(
                        "could not extract 2D domain bounds for Node field `{}` from Domain_read_Node",
                        field.name()
                    )
                })?,
        };
        let _prev = bounds.insert(field.name().to_owned(), found);
    }
    Ok(bounds)
}

pub(super) fn parse_arm_contract(
    arm: &str,
    reads_text: &str,
    cover_text: &str,
    spec: &PrintedCoreSpec,
    domain_bounds: &BTreeMap<String, FieldBounds>,
) -> Result<ArmContract, String> {
    let reads_lemmas = extract_lemmas(reads_text)?;
    let reads_name = format!("Step_reads_{arm}");
    let reads_lemma = reads_lemmas
        .iter()
        .find(|l| l.name() == reads_name)
        .ok_or_else(|| format!("missing `Lemma {reads_name}` in `{reads_name}.v`"))?;
    let (reads, field_bounds) =
        parse_step_reads_contract(reads_lemma.statement(), spec, domain_bounds)?;

    let cover_lemmas = extract_lemmas(cover_text)?;
    let cover_name = format!("Cover_{arm}");
    let cover_lemma = cover_lemmas
        .iter()
        .find(|l| l.name() == cover_name)
        .ok_or_else(|| format!("missing `Lemma {cover_name}` in `{cover_name}.v`"))?;
    let (is_cover2, cover_diff_fields) =
        parse_cover_contract(cover_lemma.statement(), spec, &reads)?;
    Ok(ArmContract {
        reads,
        field_bounds,
        is_cover2,
        cover_diff_fields,
    })
}

fn parse_step_reads_contract(
    statement: &str,
    spec: &PrintedCoreSpec,
    domain_bounds: &BTreeMap<String, FieldBounds>,
) -> Result<(BTreeSet<String>, BTreeMap<String, FieldBounds>), String> {
    let parts = split_top_arrows(statement);
    if parts.len() < 4 {
        return Err("Step_reads lemma is missing required hypotheses or conclusion".to_owned());
    }
    let concl = &parts[parts.len() - 1];
    let hyps = &parts[..parts.len() - 1];
    let mut reads = BTreeSet::new();
    let mut bounds = BTreeMap::new();
    for field in spec.node_fields() {
        let name = field.name();
        let plain_hyp = format!("{name} s = {name} t");
        let fun_needle = format!("{name} s x = {name} t x");
        let set2_needle = format!("{name} s x y = {name} t x y");
        let is_read = hyps.iter().any(|p| {
            let clean = p.trim_matches(|c: char| c == '(' || c == ')').trim();
            clean == plain_hyp
                || contains_ident_phrase(clean, &fun_needle)
                || contains_ident_phrase(clean, &set2_needle)
        });
        let expected = domain_bounds.get(name).unwrap_or(&FieldBounds::Plain);
        if is_read {
            let _ins = reads.insert(name.to_owned());
            let hyps_joined = hyps.join(" -> ");
            verify_field_bounds(field.kind(), name, &hyps_joined, concl, expected, true)?;
            verify_field_bounds(field.kind(), name, concl, concl, expected, true)?;
        } else {
            verify_field_bounds(field.kind(), name, concl, concl, expected, false)?;
        }
        let _b = bounds.insert(name.to_owned(), expected.clone());
    }
    if !concl.contains("out (Step s ") {
        return Err("Step_reads conclusion omits `out (Step s ...)` equality".to_owned());
    }
    Ok((reads, bounds))
}

fn verify_field_bounds(
    kind: &CoreFieldKind,
    name: &str,
    bounds_text: &str,
    concl: &str,
    expected: &FieldBounds,
    is_read: bool,
) -> Result<(), String> {
    if is_read {
        if !concl.contains(&format!("{name} (node (Step s")) {
            return Err(format!(
                "Step_reads conclusion omits equality for read field `{name}`"
            ));
        }
    } else if !concl.contains(&format!("kept_or_same ({name} s")) {
        return Err(format!(
            "Step_reads conclusion omits `kept_or_same` for unread field `{name}`"
        ));
    }
    match kind {
        CoreFieldKind::Plain => Ok(()),
        CoreFieldKind::Fun1 => {
            let parsed = extract_field_range1(bounds_text, name)
                .ok_or_else(|| format!("Step_reads omits 1D range bounds for field `{name}`"))?;
            if &parsed != expected {
                return Err(format!(
                    "Step_reads bounds for `{name}` differ from Domain_read_Node"
                ));
            }
            Ok(())
        }
        CoreFieldKind::Set2D => {
            let parsed = extract_field_range2(bounds_text, name)
                .ok_or_else(|| format!("Step_reads omits 2D range bounds for field `{name}`"))?;
            if &parsed != expected {
                return Err(format!(
                    "Step_reads bounds for `{name}` differ from Domain_read_Node"
                ));
            }
            Ok(())
        }
    }
}

fn parse_cover_contract(
    statement: &str,
    spec: &PrintedCoreSpec,
    reads: &BTreeSet<String>,
) -> Result<(bool, BTreeSet<String>), String> {
    let is_cover2 = if statement.contains("exists c c',") {
        true
    } else if statement.contains("exists c,") {
        false
    } else {
        return Err("Cover lemma states neither `exists c,` nor `exists c c',`".to_owned());
    };
    let mut diff_fields = BTreeSet::new();
    if is_cover2 {
        for field in spec.node_fields() {
            let name = field.name();
            if reads.contains(name) {
                continue;
            }
            let p_plain = format!("{name} (fst c) <> {name} (fst c')");
            let p_fun = format!("{name} (fst c) x <> {name} (fst c') x");
            let p_set2 = format!("{name} (fst c) x y <> {name} (fst c') x y");
            if contains_ident_phrase(statement, &p_plain)
                || contains_ident_phrase(statement, &p_fun)
                || contains_ident_phrase(statement, &p_set2)
            {
                let _ins = diff_fields.insert(name.to_owned());
            }
        }
    }
    Ok((is_cover2, diff_fields))
}
