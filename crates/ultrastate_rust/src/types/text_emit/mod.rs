// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `<dir>/states/Text.v` for cluster state-comparison proofs against `UltraCluster.Compare`.

mod compare;
mod compare_node;
mod inside;
mod inside_state;
mod types_read;

use std::path::Path;

use super::lemmas_emit::helpers::{format_instance_expr, HEADER};
use compare::emit_compare_section;
use inside::emit_inside_section;
use types_read::emit_types_and_read;

use crate::{
    ClusterSchema, CoreDomains, CoreList, CoreShape, FieldDomain, PrintedCluster, PrintedSpec,
    RustGenError,
};

/// Emits `<dir>/states/Text.v` for a cluster specification at the core's `instance`.
///
/// # Errors
/// Returns [`RustGenError`] if any non-`Node` record, `Message`, or `list` contains a subset
/// (`Set`/`Set2D`), or if required `Constants` values are missing.
pub fn emit_text_v(
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    core_list: &CoreList,
) -> Result<String, RustGenError> {
    validate_no_forbidden_subsets(shape, domains)?;
    let instance = format_instance_expr(shape, domains)?;
    let mut out = String::from(HEADER);
    out.push_str(&format!(
        "From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.\n\
         From UltraCluster Require Import Written Compare.\n\
         From Proof Require Import Spec Exec.\n\
         Import ListNotations.\n\
         Open Scope Z_scope.\n\n\
         #[local] Instance sizes' : Constants := {instance}.\n\n"
    ));
    emit_types_and_read(&mut out, cluster, shape, domains, schema)?;
    emit_inside_section(&mut out, spec, cluster, shape, domains, schema);
    emit_compare_section(&mut out, cluster, domains, schema, core_list);
    Ok(out)
}

/// Writes `Text.v` into `<files_dir>/states/Text.v`.
///
/// # Errors
/// Returns [`RustGenError`] if creating the directory or writing `Text.v` fails.
pub fn write_text_to_dir(files_dir: &Path, text_v: &str) -> Result<(), RustGenError> {
    let dir = files_dir.join("states");
    std::fs::create_dir_all(&dir)
        .map_err(|e| RustGenError::at(dir.display().to_string(), e.to_string()))?;
    let path = dir.join("Text.v");
    std::fs::write(&path, text_v)
        .map_err(|e| RustGenError::at(path.display().to_string(), e.to_string()))
}

/// Checks `<files_dir>/states/Text.v` against `expected` without writing to disk.
///
/// # Errors
/// Returns [`RustGenError`] if `Text.v` is missing or differs from `expected`.
pub fn check_text_on_disk(files_dir: &Path, expected: &str) -> Result<(), RustGenError> {
    let path = files_dir.join("states").join("Text.v");
    let actual = std::fs::read_to_string(&path).map_err(|_| {
        RustGenError::at(
            path.display().to_string(),
            "generated states/Text.v is missing on disk",
        )
    })?;
    if actual != expected {
        return Err(RustGenError::at(
            path.display().to_string(),
            "generated states/Text.v differs from disk (--check)",
        ));
    }
    Ok(())
}

fn validate_no_forbidden_subsets(
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<(), RustGenError> {
    for (rec, fields) in domains.all_records() {
        for (fname, dom) in fields {
            if rec == "Node" {
                check_no_subset_in_list(&format!("Node.{fname}"), dom)?;
            } else {
                check_no_subset_anywhere(&format!("{rec}.{fname}"), dom)?;
            }
        }
    }
    for (ind, variants) in domains.all_inductives() {
        if ind == "Event" {
            continue;
        }
        for (vname, args) in variants {
            for (aname, dom) in args {
                check_no_subset_anywhere(&format!("{ind}.{vname}.{aname}"), dom)?;
            }
        }
    }
    if let Some(msg) = shape.message() {
        let msg_vars = domains.all_inductives().get("Message");
        for v in msg.variants() {
            let args = msg_vars
                .and_then(|vs| {
                    vs.iter()
                        .find(|(n, _)| n == v.name())
                        .map(|(_, a)| a.as_slice())
                })
                .or_else(|| {
                    shape
                        .event_map()
                        .get(v.name())
                        .and_then(|ev| domains.event_args(ev))
                });
            if let Some(args) = args {
                for (aname, dom) in args {
                    check_no_subset_anywhere(&format!("Message.{}.{aname}", v.name()), dom)?;
                }
            }
        }
    }
    Ok(())
}

fn check_no_subset_in_list(place: &str, dom: &FieldDomain) -> Result<(), RustGenError> {
    match dom {
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            check_no_subset_anywhere(place, elem)
        }
        FieldDomain::Fun { value, .. } => check_no_subset_in_list(place, value),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Set { .. }
        | FieldDomain::Set2D { .. } => Ok(()),
    }
}

fn check_no_subset_anywhere(place: &str, dom: &FieldDomain) -> Result<(), RustGenError> {
    match dom {
        FieldDomain::Set { .. } | FieldDomain::Set2D { .. } => Err(RustGenError::at(
            place,
            "Text.v refuses a subset inside a non-Node record, Message, or list",
        )),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            check_no_subset_anywhere(place, elem)
        }
        FieldDomain::Fun { value, .. } => check_no_subset_anywhere(place, value),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::{check_no_subset_anywhere, check_no_subset_in_list};
    use crate::FieldDomain;

    #[test]
    fn test_refuses_forbidden_subsets() {
        let set_dom = FieldDomain::Set { lo: 0, hi: 2 };
        let set2d_dom = FieldDomain::Set2D {
            outer_lo: 0,
            outer_hi: 1,
            inner_lo: 0,
            inner_hi: 2,
        };
        assert!(check_no_subset_anywhere("AuxRec.s", &set_dom)
            .unwrap_err()
            .to_string()
            .contains("subset"));
        assert!(check_no_subset_anywhere("Message.M.s", &set2d_dom)
            .unwrap_err()
            .to_string()
            .contains("subset"));
        let seq_set = FieldDomain::Seq {
            max_len: 2,
            elem: Box::new(set_dom.clone()),
        };
        assert!(check_no_subset_in_list("Node.xs", &seq_set)
            .unwrap_err()
            .to_string()
            .contains("subset"));
        let tab_set = FieldDomain::Table {
            lo: 0,
            hi: 1,
            elem: Box::new(set_dom.clone()),
        };
        assert!(check_no_subset_in_list("Node.ts", &tab_set)
            .unwrap_err()
            .to_string()
            .contains("subset"));
        assert!(check_no_subset_in_list("Node.quorum", &set_dom).is_ok());
        assert!(check_no_subset_in_list("Node.voters", &set2d_dom).is_ok());
    }
}
