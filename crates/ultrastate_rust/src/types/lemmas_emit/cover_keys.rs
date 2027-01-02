// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Key-domain predicates and extraction expressions emitted into `Cover_<Arm>.v`.

use super::helpers::{domain_prop_for, format_z};
use crate::FieldDomain;

pub(super) fn key_part_prop(var: &str, dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, value } => format!(
            "(length {var} = length (zr {} {}) /\\ forall x, In x {var} -> {})",
            format_z(*lo),
            format_z(*hi),
            domain_prop_for("x", value)
        ),
        FieldDomain::Set { lo, hi } => format!(
            "(length {var} = length (zr {} {}))",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(length {var} = length (zr {} {}) /\\ forall r, In r {var} -> length r = length (zr {} {}))",
            format_z(*outer_lo),
            format_z(*outer_hi),
            format_z(*inner_lo),
            format_z(*inner_hi)
        ),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => domain_prop_for(var, dom),
    }
}

pub(super) fn key_expr_from_node(fname: &str, dom: &FieldDomain, node: &str) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, .. } | FieldDomain::Set { lo, hi } => format!(
            "(map (fun x => {fname} {node} x) (zr {} {}))",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(map (fun x => map (fun y => {fname} {node} x y) (zr {} {})) (zr {} {}))",
            format_z(*inner_lo),
            format_z(*inner_hi),
            format_z(*outer_lo),
            format_z(*outer_hi)
        ),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => format!("({fname} {node})"),
    }
}

pub(super) fn key_expr_from_arg(var: &str, dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, .. } | FieldDomain::Set { lo, hi } => {
            format!("(map {var} (zr {} {}))", format_z(*lo), format_z(*hi))
        }
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(map (fun x => map ({var} x) (zr {} {})) (zr {} {}))",
            format_z(*inner_lo),
            format_z(*inner_hi),
            format_z(*outer_lo),
            format_z(*outer_hi)
        ),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => var.to_owned(),
    }
}
