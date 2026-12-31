// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Two differing `cover2` fillings per domain (`fill0`, `fill1`), differing at every part that
//! admits at least two distinct values.

use super::super::rust_emit::absent::eval_record_const_fields;
use super::super::rust_emit::{rust_type_for, seq_struct_name};
use super::enumerate::opt_record_flag_and_const;
use crate::{to_snake_case, CoreDomains, FieldDomain, PrintedSpec, RustGenError};

/// Returns two Rust expressions `(fill0, fill1)` differing at every part with `>= 2` values.
pub(super) fn two_fillings_expr(
    crate_name: &str,
    dom: &FieldDomain,
    spec: &PrintedSpec,
    domains: &CoreDomains,
) -> Result<(String, String), RustGenError> {
    match dom {
        FieldDomain::IntRange { lo, hi, extra } => {
            let ty = domains.int_width().as_rust();
            let f0 = extra.filter(|c| *c < *lo || *c > *hi).unwrap_or(*lo);
            let f1 = if *hi != f0 { *hi } else { *lo };
            Ok((format!("{f0}_{ty}"), format!("{f1}_{ty}")))
        }
        FieldDomain::Bool => Ok(("false".to_owned(), "true".to_owned())),
        FieldDomain::Enum(name) => {
            let vars = domains
                .all_enums()
                .get(name)
                .ok_or_else(|| RustGenError::at(name, "missing enum"))?;
            let first = vars.first().map_or("", String::as_str);
            let last = vars.last().map_or(first, String::as_str);
            Ok((
                format!(
                    "{crate_name}::{name}::{}",
                    domains.names().rust_variant(name, first)
                ),
                format!(
                    "{crate_name}::{name}::{}",
                    domains.names().rust_variant(name, last)
                ),
            ))
        }
        FieldDomain::Set { lo, hi } => Ok(set_fillings(crate_name, *lo, *hi)),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => {
            let olen = usize::try_from((outer_hi - outer_lo + 1).max(0)).unwrap_or(0);
            let (s0, s1) = set_fillings(crate_name, *inner_lo, *inner_hi);
            Ok((format!("[{s0}; {olen}]"), format!("[{s1}; {olen}]")))
        }
        FieldDomain::Fun { lo, hi, value }
        | FieldDomain::Table {
            lo,
            hi,
            elem: value,
        } => {
            let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            let (v0, v1) = two_fillings_expr(crate_name, value, spec, domains)?;
            Ok((format!("[{v0}; {len}]"), format!("[{v1}; {len}]")))
        }
        FieldDomain::Seq { max_len, elem } => {
            let name = seq_struct_name(*max_len, &rust_type_for(elem, domains));
            if *max_len == 0 {
                let e = format!("{crate_name}::{name}::EMPTY");
                return Ok((e.clone(), e));
            }
            let (e0, _) = two_fillings_expr(crate_name, elem, spec, domains)?;
            Ok((
                format!("{crate_name}::{name}::EMPTY"),
                format!(
                    "{crate_name}::{name}::try_from_slice(&[{e0}]).unwrap_or({crate_name}::{name}::EMPTY)"
                ),
            ))
        }
        FieldDomain::Record(name) | FieldDomain::OptRecord { record: name, .. } => {
            record_fillings(crate_name, name, spec, domains)
        }
        FieldDomain::Inductive(name) => inductive_fillings(crate_name, name, spec, domains),
    }
}

fn set_fillings(crate_name: &str, lo: i64, hi: i64) -> (String, String) {
    let w = u32::try_from((hi - lo + 1).max(0)).unwrap_or(0);
    let mask: u64 = if w >= 64 { u64::MAX } else { (1u64 << w) - 1 };
    let empty = format!("{crate_name}::Set::EMPTY");
    let full = format!(
        "match {crate_name}::SetBits::try_from({mask}_u64) {{ Ok(raw) => match {crate_name}::Set::try_new(raw, {w}) {{ Some(s) => s, None => {empty} }}, Err(_) => {empty} }}"
    );
    (empty, full)
}

fn record_fillings(
    crate_name: &str,
    name: &str,
    spec: &PrintedSpec,
    domains: &CoreDomains,
) -> Result<(String, String), RustGenError> {
    let fields = domains
        .record_fields(name)
        .ok_or_else(|| RustGenError::at(name, "missing record"))?;
    if let Some((flag, absent_const)) = opt_record_flag_and_const(domains, name) {
        let vals = eval_record_const_fields(spec, domains, name, absent_const)?;
        let prefix = format!("{crate_name}::");
        let mut absent_args = Vec::with_capacity(fields.len());
        for (f, _) in fields {
            let v = vals.get(f).ok_or_else(|| {
                RustGenError::at(name, format!("absent constant missing field `{f}`"))
            })?;
            absent_args.push(v.to_rust_expr(domains, &prefix)?);
        }
        let mut present_args = Vec::with_capacity(fields.len());
        for (f, fd) in fields {
            if f == flag {
                present_args.push("true".to_owned());
            } else {
                present_args.push(two_fillings_expr(crate_name, fd, spec, domains)?.1);
            }
        }
        return Ok((
            format!(
                "{crate_name}::{name}::try_new({}).unwrap_or({crate_name}::{name}::FILL)",
                absent_args.join(", ")
            ),
            format!(
                "{crate_name}::{name}::try_new({}).unwrap_or({crate_name}::{name}::FILL)",
                present_args.join(", ")
            ),
        ));
    }
    let mut a0 = Vec::with_capacity(fields.len());
    let mut a1 = Vec::with_capacity(fields.len());
    for (_, fd) in fields {
        let (f0, f1) = two_fillings_expr(crate_name, fd, spec, domains)?;
        a0.push(f0);
        a1.push(f1);
    }
    Ok((
        format!(
            "{crate_name}::{name}::try_new({}).unwrap_or({crate_name}::{name}::FILL)",
            a0.join(", ")
        ),
        format!(
            "{crate_name}::{name}::try_new({}).unwrap_or({crate_name}::{name}::FILL)",
            a1.join(", ")
        ),
    ))
}

fn inductive_fillings(
    crate_name: &str,
    name: &str,
    spec: &PrintedSpec,
    domains: &CoreDomains,
) -> Result<(String, String), RustGenError> {
    let vars = domains
        .all_inductives()
        .get(name)
        .ok_or_else(|| RustGenError::at(name, "missing inductive"))?;
    let first = vars
        .first()
        .ok_or_else(|| RustGenError::at(name, "empty inductive"))?;
    let last = vars.last().unwrap_or(first);
    let build = |vname: &str,
                 args: &[(String, FieldDomain)],
                 pick_second: bool|
     -> Result<String, RustGenError> {
        let ctor = to_snake_case(vname);
        if args.is_empty() {
            return Ok(format!("{crate_name}::{name}::{ctor}()"));
        }
        let mut call = Vec::with_capacity(args.len());
        for (_, ad) in args {
            let (f0, f1) = two_fillings_expr(crate_name, ad, spec, domains)?;
            call.push(if pick_second { f1 } else { f0 });
        }
        Ok(format!(
            "{crate_name}::{name}::{ctor}({}).unwrap_or({crate_name}::{name}::FILL)",
            call.join(", ")
        ))
    };
    Ok((
        build(&first.0, &first.1, false)?,
        build(&last.0, &last.1, true)?,
    ))
}
