// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Shared Gallina formatting helpers for `UltraStep` lemma emission.

use crate::{CoreDomains, CoreShape, FieldDomain, PrintedDef, PrintedSpec, RustGenError};

pub(super) const HEADER: &str = "\
(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the \"License\").
 * SPDX-License-Identifier: Apache-2.0
 *)
";

pub(super) fn format_z(n: i64) -> String {
    if n < 0 {
        format!("({n})")
    } else {
        n.to_string()
    }
}

pub(super) fn format_instance_expr(
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    let mut parts = vec![shape.constants().constructor().to_owned()];
    for field in shape.constants().fields() {
        if let Some(v) = domains.const_ints().get(field.name()) {
            parts.push(format_z(*v));
        } else if let Some(b) = domains.const_bools().get(field.name()) {
            parts.push(if *b { "true" } else { "false" }.to_owned());
        } else {
            return Err(RustGenError::at(
                "Constants",
                format!("missing constant value for `{}`", field.name()),
            ));
        }
    }
    Ok(parts.join(" "))
}

/// Returns the raw Gallina type of a field or event constructor argument.
pub(super) fn rocq_raw_type(dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::IntRange { .. } => "Z".to_owned(),
        FieldDomain::Bool => "bool".to_owned(),
        FieldDomain::Enum(n) | FieldDomain::Record(n) | FieldDomain::Inductive(n) => n.clone(),
        FieldDomain::OptRecord { record, .. } => record.clone(),
        FieldDomain::Fun { value, .. } => format!("Z -> {}", rocq_raw_type(value)),
        FieldDomain::Set { .. } => "Z -> bool".to_owned(),
        FieldDomain::Set2D { .. } => "Z -> Z -> bool".to_owned(),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            format!("list ({})", rocq_raw_type(elem))
        }
    }
}

/// Maps an event constructor name to its `(message_ctor, args)` when it is a cluster arrival
/// event via `of_message`.
pub(super) fn arrival_message_for<'a>(shape: &'a CoreShape, arm: &str) -> Option<&'a str> {
    shape
        .event_map()
        .iter()
        .find(|(_, ev)| ev.as_str() == arm)
        .map(|(msg, _)| msg.as_str())
}

/// Returns the Rocq type expression of a key part matching `Cover.v` `keys_<Arm>`.
pub(super) fn key_part_rocq_type(dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::IntRange { .. } => "Z".to_owned(),
        FieldDomain::Bool => "bool".to_owned(),
        FieldDomain::Enum(n) | FieldDomain::Record(n) | FieldDomain::Inductive(n) => n.clone(),
        FieldDomain::OptRecord { record, .. } => record.clone(),
        FieldDomain::Fun { value, .. } => format!("list ({})", key_part_rocq_type(value)),
        FieldDomain::Set { .. } => "list bool".to_owned(),
        FieldDomain::Set2D { .. } => "list (list bool)".to_owned(),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            format!("list ({})", key_part_rocq_type(elem))
        }
    }
}

/// Returns the Gallina Boolean equality function for a `FieldDomain` (matching `Same` instances).
pub(super) fn eqb_for_domain(dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::IntRange { .. } => "Z.eqb".to_owned(),
        FieldDomain::Bool => "Bool.eqb".to_owned(),
        FieldDomain::Enum(n) | FieldDomain::Record(n) | FieldDomain::Inductive(n) => {
            if n == "Node" {
                "node_eqb".to_owned()
            } else {
                format!("core_{n}_eqb")
            }
        }
        FieldDomain::OptRecord { record, .. } => format!("core_{record}_eqb"),
        FieldDomain::Fun { value, .. } => format!("(list_eqb {})", eqb_for_domain(value)),
        FieldDomain::Set { .. } => "(list_eqb Bool.eqb)".to_owned(),
        FieldDomain::Set2D { .. } => "(list_eqb (list_eqb Bool.eqb))".to_owned(),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            format!("(list_eqb {})", eqb_for_domain(elem))
        }
    }
}

/// Returns the Gallina list of all values in `dom`, matching `Cover.v` and `enumerate.rs` 1:1.
pub(super) fn val_list_for_domain(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    dom: &FieldDomain,
) -> Result<String, RustGenError> {
    match dom {
        FieldDomain::IntRange { lo, hi, extra } => {
            let base = format!("zr {} {}", format_z(*lo), format_z(*hi));
            if let Some(c) = extra.filter(|c| *c < *lo || *c > *hi) {
                Ok(format!("({} :: {base})", format_z(c)))
            } else {
                Ok(format!("({base})"))
            }
        }
        FieldDomain::Bool => Ok("bools".to_owned()),
        FieldDomain::Enum(name) => {
            let vars = domains
                .all_enums()
                .get(name)
                .ok_or_else(|| RustGenError::at(name, "missing enum"))?;
            Ok(format!("[{}]", vars.join("; ")))
        }
        FieldDomain::Set { lo, hi } => Ok(format!(
            "(tables (length (zr {} {})) bools)",
            format_z(*lo),
            format_z(*hi)
        )),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => Ok(format!(
            "(tables (length (zr {} {})) (tables (length (zr {} {})) bools))",
            format_z(*outer_lo),
            format_z(*outer_hi),
            format_z(*inner_lo),
            format_z(*inner_hi)
        )),
        FieldDomain::Fun { lo, hi, value }
        | FieldDomain::Table {
            lo,
            hi,
            elem: value,
        } => Ok(format!(
            "(tables (length (zr {} {})) {})",
            format_z(*lo),
            format_z(*hi),
            val_list_for_domain(spec, domains, value)?
        )),
        FieldDomain::Seq { max_len, elem } => Ok(format!(
            "(seqs {max_len} {})",
            val_list_for_domain(spec, domains, elem)?
        )),
        FieldDomain::Record(name) | FieldDomain::OptRecord { record: name, .. } => {
            record_val_list(spec, domains, name)
        }
        FieldDomain::Inductive(name) => inductive_val_list(spec, domains, name),
    }
}

fn record_val_list(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    name: &str,
) -> Result<String, RustGenError> {
    let fields = domains
        .record_fields(name)
        .ok_or_else(|| RustGenError::at(name, "missing record"))?;
    let ctor = match spec.get(name) {
        Some(PrintedDef::Record(r)) => r.constructor().to_owned(),
        _ => format!("mk{name}"),
    };
    let opt = match domains.opt_record(name) {
        Some(FieldDomain::OptRecord {
            flag, absent_const, ..
        }) => Some((flag.as_str(), absent_const.as_str())),
        Some(
            FieldDomain::IntRange { .. }
            | FieldDomain::Bool
            | FieldDomain::Enum(_)
            | FieldDomain::Record(_)
            | FieldDomain::Inductive(_)
            | FieldDomain::Fun { .. }
            | FieldDomain::Set { .. }
            | FieldDomain::Set2D { .. }
            | FieldDomain::Seq { .. }
            | FieldDomain::Table { .. },
        )
        | None => None,
    };
    if let Some((flag, absent_const)) = opt {
        let vars: Vec<(&str, &FieldDomain)> = fields
            .iter()
            .filter(|(f, _)| f != flag)
            .map(|(f, d)| (f.as_str(), d))
            .collect();
        let ctor_args: Vec<String> = fields
            .iter()
            .map(|(f, _)| {
                if f == flag {
                    "true".to_owned()
                } else {
                    format!("v_{f}")
                }
            })
            .collect();
        let mut expr = format!("[{ctor} {}]", ctor_args.join(" "));
        for (f, d) in vars.into_iter().rev() {
            let vl = val_list_for_domain(spec, domains, d)?;
            expr = format!("flat_map (fun v_{f} => {expr}) {vl}");
        }
        return Ok(format!("({absent_const} :: {expr})"));
    }
    let ctor_args: Vec<String> = fields.iter().map(|(f, _)| format!("v_{f}")).collect();
    let mut expr = format!("[{ctor} {}]", ctor_args.join(" "));
    for (f, d) in fields.iter().rev() {
        let vl = val_list_for_domain(spec, domains, d)?;
        expr = format!("flat_map (fun v_{f} => {expr}) {vl}");
    }
    Ok(format!("({expr})"))
}

fn inductive_val_list(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    name: &str,
) -> Result<String, RustGenError> {
    let vars = domains
        .all_inductives()
        .get(name)
        .ok_or_else(|| RustGenError::at(name, "missing inductive"))?;
    let mut chunks = Vec::with_capacity(vars.len());
    for (vname, args) in vars {
        if args.is_empty() {
            chunks.push(format!("[{vname}]"));
            continue;
        }
        let names: Vec<String> = args.iter().map(|(a, _)| format!("a_{a}")).collect();
        let mut expr = format!("[{vname} {}]", names.join(" "));
        for (a, d) in args.iter().rev() {
            let vl = val_list_for_domain(spec, domains, d)?;
            expr = format!("flat_map (fun a_{a} => {expr}) {vl}");
        }
        chunks.push(expr);
    }
    Ok(format!("({})", chunks.join(" ++ ")))
}

/// Formats a domain proposition over `expr` matching `Spec.v`'s read forms, using depth-indexed
/// binder names so nested quantifiers never shadow outer variables.
pub(super) fn domain_prop_for(expr: &str, dom: &FieldDomain) -> String {
    domain_prop_at(expr, dom, 0)
}

fn domain_prop_at(expr: &str, dom: &FieldDomain, depth: usize) -> String {
    let v = format!("dx_{depth}");
    let v2 = format!("dy_{depth}");
    match dom {
        FieldDomain::IntRange { lo, hi, extra } => {
            let base = format!("{} <= {expr} <= {}", format_z(*lo), format_z(*hi));
            if let Some(c) = extra.filter(|c| *c < *lo || *c > *hi) {
                format!("({base} \\/ {expr} = {})", format_z(c))
            } else {
                base
            }
        }
        FieldDomain::Bool | FieldDomain::Enum(_) => "True".to_owned(),
        FieldDomain::Record(n) | FieldDomain::OptRecord { record: n, .. } => {
            format!("{n}OK ({expr})")
        }
        FieldDomain::Inductive(n) => format!("{n}OK ({expr})"),
        FieldDomain::Fun { lo, hi, value } => format!(
            "(forall {v}, {} <= {v} <= {} -> {})",
            format_z(*lo),
            format_z(*hi),
            domain_prop_at(&format!("{expr} {v}"), value, depth + 1)
        ),
        FieldDomain::Set { lo, hi } => format!(
            "(forall {v}, {expr} {v} = true -> {} <= {v} <= {})",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall {v}, {} <= {v} <= {} -> forall {v2}, {expr} {v} {v2} = true -> {} <= {v2} <= {})",
            format_z(*outer_lo),
            format_z(*outer_hi),
            format_z(*inner_lo),
            format_z(*inner_hi)
        ),
        FieldDomain::Seq { max_len, elem } => format!(
            "(len ({expr}) <= {max_len} /\\ forall {v}, In {v} ({expr}) -> {})",
            domain_prop_at(&v, elem, depth + 1)
        ),
        FieldDomain::Table { lo, hi, elem } => format!(
            "(is_table {} {} ({expr}) /\\ forall {v}, In {v} ({expr}) -> {})",
            format_z(*lo),
            format_z(*hi),
            domain_prop_at(&v, elem, depth + 1)
        ),
    }
}

/// Builds a left-associated Gallina nested tuple expression from non-empty `parts` (`tt` if empty).
pub(super) fn tuple_expr(parts: &[String]) -> String {
    let Some((first, rest)) = parts.split_first() else {
        return "tt".to_owned();
    };
    let mut acc = first.clone();
    for p in rest {
        acc = format!("({acc}, {p})");
    }
    acc
}

/// Builds a left-associated Gallina product type from non-empty `parts` (`unit` if empty).
pub(super) fn tuple_type(parts: &[String]) -> String {
    let Some((first, rest)) = parts.split_first() else {
        return "unit".to_owned();
    };
    let mut acc = first.clone();
    for p in rest {
        acc = format!("({acc} * {p})");
    }
    acc
}

/// Returns `true` when every field/arg of `dom` admits a decidable `Same` equality instance.
pub(super) fn domain_has_same(dom: &FieldDomain, domains: &CoreDomains) -> bool {
    match dom {
        FieldDomain::IntRange { .. } | FieldDomain::Bool | FieldDomain::Enum(_) => true,
        FieldDomain::Fun { .. } | FieldDomain::Set { .. } | FieldDomain::Set2D { .. } => false,
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            domain_has_same(elem, domains)
        }
        FieldDomain::Record(n) | FieldDomain::OptRecord { record: n, .. } => domains
            .record_fields(n)
            .is_some_and(|fs| fs.iter().all(|(_, d)| domain_has_same(d, domains))),
        FieldDomain::Inductive(n) => domains.all_inductives().get(n).is_some_and(|vs| {
            vs.iter()
                .all(|(_, ps)| ps.iter().all(|(_, d)| domain_has_same(d, domains)))
        }),
    }
}
