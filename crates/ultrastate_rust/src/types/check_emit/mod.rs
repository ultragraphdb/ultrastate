// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `<folder>/out/<crate>/src/bin/check.rs` (built-in `std` only) generating chunked
//! `Lib.v`, `Init.v`, and per-arm `Cases_<Arm>.v` files for Rocq to verify as the oracle.

mod enumerate;
mod fillings;
mod gallina;
mod lib_cases;
mod shards;

use std::collections::{BTreeMap, BTreeSet};

use crate::{CoreDomains, CoreShape, FieldDomain, RustGenError};

/// Maximum cases per chunk definition `cases_<Arm>_<i>`.
pub const CHUNK_SIZE: usize = 4_096;

/// Default per-arm case budget (refuses oversized arms before emitting `check.rs`).
pub const DEFAULT_ARM_BUDGET: usize = 250_000;

/// Metadata for one `Step` arm's case generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmCasePlan {
    arm: String,
    is_cover2: bool,
    key_count: usize,
    total_cases: usize,
    read_fields: Vec<String>,
    unread_fields: Vec<String>,
}

impl ArmCasePlan {
    /// Event constructor name of the arm.
    #[must_use]
    pub fn arm(&self) -> &str {
        &self.arm
    }

    /// Whether the arm requires `cover2` (at least one unread field has `>= 2` values).
    #[must_use]
    pub const fn is_cover2(&self) -> bool {
        self.is_cover2
    }

    /// Number of distinct keys.
    #[must_use]
    pub const fn key_count(&self) -> usize {
        self.key_count
    }

    /// Total emitted cases (`key_count` for `cover1`, `2 * key_count` for `cover2`).
    #[must_use]
    pub const fn total_cases(&self) -> usize {
        self.total_cases
    }
}

/// Computes `cover1`/`cover2` plans and checks every arm against `arm_budget`.
///
/// # Errors
/// Returns [`RustGenError`] if any arm's domain cardinality overflows or exceeds `arm_budget`.
pub fn plan_arm_cases(
    shape: &CoreShape,
    domains: &CoreDomains,
    expected_reads: &BTreeMap<String, BTreeSet<String>>,
    arm_budget: usize,
) -> Result<Vec<ArmCasePlan>, RustGenError> {
    let node_fields = domains
        .record_fields("Node")
        .ok_or_else(|| RustGenError::at("Node", "missing `Node` domains"))?;
    let mut plans = Vec::with_capacity(shape.event().variants().len());
    for variant in shape.event().variants() {
        let arm = variant.name();
        let reads = expected_reads
            .get(arm)
            .ok_or_else(|| RustGenError::at(arm, "missing expected read set"))?;
        let mut key_count: usize = 1;
        let mut read_fields = Vec::new();
        let mut unread_fields = Vec::new();
        let mut is_cover2 = false;
        for (fname, fdom) in node_fields {
            if reads.contains(fname) {
                read_fields.push(fname.clone());
                let card = domain_cardinality(fdom, domains)?;
                key_count = key_count
                    .checked_mul(card)
                    .ok_or_else(|| RustGenError::at(arm, "case key count overflow"))?;
            } else {
                unread_fields.push(fname.clone());
                if fdom.has_at_least_two_values(domains) {
                    is_cover2 = true;
                }
            }
        }
        if let Some(ev_args) = domains.event_args(arm) {
            for (_, adom) in ev_args {
                let card = domain_cardinality(adom, domains)?;
                key_count = key_count
                    .checked_mul(card)
                    .ok_or_else(|| RustGenError::at(arm, "case key count overflow"))?;
            }
        }
        let mult = if is_cover2 { 2 } else { 1 };
        let total_cases = key_count
            .checked_mul(mult)
            .ok_or_else(|| RustGenError::at(arm, "total case count overflow"))?;
        if total_cases > arm_budget {
            return Err(RustGenError::at(
                arm,
                format!("arm case count {total_cases} exceeds budget {arm_budget}"),
            ));
        }
        plans.push(ArmCasePlan {
            arm: arm.to_owned(),
            is_cover2,
            key_count,
            total_cases,
            read_fields,
            unread_fields,
        });
    }
    Ok(plans)
}

/// Emits `src/bin/check.rs` helper functions (excluding `fn main()`) for reuse by single-machine
/// and multi-file cluster check binaries.
///
/// # Errors
/// Returns [`RustGenError`] if any arm exceeds `arm_budget` or uses an unenumerable domain.
pub(crate) fn emit_check_core_fns(
    crate_name: &str,
    spec: &crate::PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    expected_reads: &BTreeMap<String, BTreeSet<String>>,
    arm_budget: usize,
) -> Result<(String, Vec<ArmCasePlan>), RustGenError> {
    crate::types::lemmas_emit::validate_event_set_subset_of(spec, shape, domains)?;
    let plans = plan_arm_cases(shape, domains, expected_reads, arm_budget)?;
    let mut out = format!(
        "const CHUNK_SIZE: usize = {CHUNK_SIZE};\n\n\
         pub(crate) fn emit_all_core_cases(dir: &std::path::Path) {{\n\
             if let Err(err) = std::fs::create_dir_all(dir) {{\n\
                 eprintln!(\"cannot create output dir: {{err}}\");\n\
                 std::process::exit(1);\n\
             }}\n\
             write_file(&dir.join(\"Lib.v\"), &emit_lib_v());\n\
             write_file(&dir.join(\"Init.v\"), &emit_init_v());\n"
    );
    for plan in &plans {
        out.push_str(&format!(
            "    emit_cases_{}(dir);\n",
            crate::to_snake_case(&plan.arm)
        ));
    }
    out.push_str(
        "}\n\n\
         pub(crate) fn write_file(path: &std::path::Path, text: &str) {\n\
             if let Err(err) = std::fs::write(path, text) {\n\
                 eprintln!(\"cannot write {}: {err}\", path.display());\n\
                 std::process::exit(1);\n\
             }\n\
         }\n\n",
    );
    lib_cases::append_lib_cases(&mut out, crate_name, domains.set_width().is_some());
    let has_plain_arm = plans
        .iter()
        .any(|p| !shards::has_set_event_arg(domains.event_args(&p.arm).unwrap_or(&[])));
    shards::append_shard_helpers(&mut out, has_plain_arm);
    gallina::append_formatters(&mut out, crate_name, spec, shape, domains, has_plain_arm)?;
    gallina::append_init_and_arms(&mut out, crate_name, spec, shape, domains, &plans)?;
    Ok((out, plans))
}

/// Emits `<folder>/out/<crate>/src/bin/check.rs` using built-in `std` only.
///
/// # Errors
/// Returns [`RustGenError`] if any arm exceeds `arm_budget` or uses an unenumerable domain.
pub fn emit_check_rs(
    crate_name: &str,
    spec: &crate::PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    expected_reads: &BTreeMap<String, BTreeSet<String>>,
    arm_budget: usize,
) -> Result<(String, Vec<ArmCasePlan>), RustGenError> {
    let (core_fns, plans) =
        emit_check_core_fns(crate_name, spec, shape, domains, expected_reads, arm_budget)?;
    let mut out = String::from(
        "// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.\n\
         //\n\
         // Licensed under the Apache License, Version 2.0 (the \"License\").\n\
         // SPDX-License-Identifier: Apache-2.0\n\
         \n\
         //! Case emitter binary (built-in `std` only): writes `Lib.v`, `Init.v`, and chunked\n\
         //! `Cases_<Arm>.v` files for Rocq to check as the oracle.\n\
         \n\
         fn main() {\n\
             let args: Vec<String> = std::env::args().skip(1).collect();\n\
             let out_dir = args.first().map_or(\".\", String::as_str);\n\
             emit_all_core_cases(std::path::Path::new(out_dir));\n\
         }\n\n",
    );
    out.push_str(&core_fns);
    Ok((out, plans))
}

fn domain_cardinality(dom: &FieldDomain, domains: &CoreDomains) -> Result<usize, RustGenError> {
    match dom {
        FieldDomain::IntRange { lo, hi, extra } => range_card(*lo, *hi, *extra),
        FieldDomain::Bool => Ok(2),
        FieldDomain::Enum(name) => Ok(domains.all_enums().get(name).map_or(0, Vec::len)),
        FieldDomain::Set { lo, hi } => set_card(*lo, *hi),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => {
            let outer = usize::try_from((outer_hi - outer_lo + 1).max(0))
                .map_err(|_| RustGenError::new("Set2D outer overflow"))?;
            pow_card(outer, set_card(*inner_lo, *inner_hi)?, "Set2D")
        }
        FieldDomain::Fun { lo, hi, value }
        | FieldDomain::Table {
            lo,
            hi,
            elem: value,
        } => {
            let len = usize::try_from((hi - lo + 1).max(0))
                .map_err(|_| RustGenError::new("array length overflow"))?;
            pow_card(len, domain_cardinality(value, domains)?, "array")
        }
        FieldDomain::Seq { max_len, elem } => seq_card(*max_len, elem, domains),
        FieldDomain::Record(name) | FieldDomain::OptRecord { record: name, .. } => {
            record_card(name, domains)
        }
        FieldDomain::Inductive(name) => inductive_card(name, domains),
    }
}

fn range_card(lo: i64, hi: i64, extra: Option<i64>) -> Result<usize, RustGenError> {
    let base = hi
        .checked_sub(lo)
        .and_then(|d| d.checked_add(1))
        .ok_or_else(|| RustGenError::new("range cardinality overflow"))?
        .max(0);
    let total = base + i64::from(extra.is_some_and(|c| c < lo || c > hi));
    usize::try_from(total).map_err(|_| RustGenError::new("range cardinality past usize"))
}

fn set_card(lo: i64, hi: i64) -> Result<usize, RustGenError> {
    let w =
        u32::try_from((hi - lo + 1).max(0)).map_err(|_| RustGenError::new("Set width overflow"))?;
    if w >= usize::BITS {
        return Err(RustGenError::new("Set cardinality past usize"));
    }
    Ok(1usize << w)
}

fn pow_card(len: usize, base: usize, label: &str) -> Result<usize, RustGenError> {
    let mut acc = 1usize;
    for _ in 0..len {
        acc = acc
            .checked_mul(base)
            .ok_or_else(|| RustGenError::new(format!("{label} cardinality overflow")))?;
    }
    Ok(acc)
}

fn seq_card(
    max_len: usize,
    elem: &FieldDomain,
    domains: &CoreDomains,
) -> Result<usize, RustGenError> {
    let ec = domain_cardinality(elem, domains)?;
    let mut total = 0usize;
    let mut pow = 1usize;
    for _ in 0..=max_len {
        total = total
            .checked_add(pow)
            .ok_or_else(|| RustGenError::new("Seq cardinality overflow"))?;
        pow = pow
            .checked_mul(ec)
            .ok_or_else(|| RustGenError::new("Seq cardinality overflow"))?;
    }
    Ok(total)
}

fn record_card(name: &str, domains: &CoreDomains) -> Result<usize, RustGenError> {
    let fields = domains
        .record_fields(name)
        .ok_or_else(|| RustGenError::at(name, "missing record domains"))?;
    let opt_flag = match domains.opt_record(name) {
        Some(FieldDomain::OptRecord { flag, .. }) => Some(flag.as_str()),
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
    let mut acc = 1usize;
    for (fname, fd) in fields {
        if opt_flag == Some(fname.as_str()) {
            continue;
        }
        acc = acc
            .checked_mul(domain_cardinality(fd, domains)?)
            .ok_or_else(|| RustGenError::new("Record cardinality overflow"))?;
    }
    if opt_flag.is_some() {
        acc.checked_add(1)
            .ok_or_else(|| RustGenError::new("OptRecord cardinality overflow"))
    } else {
        Ok(acc)
    }
}

fn inductive_card(name: &str, domains: &CoreDomains) -> Result<usize, RustGenError> {
    let vars = domains
        .all_inductives()
        .get(name)
        .ok_or_else(|| RustGenError::at(name, "missing inductive domains"))?;
    let mut total = 0usize;
    for (_, ps) in vars {
        let mut acc = 1usize;
        for (_, fd) in ps {
            acc = acc
                .checked_mul(domain_cardinality(fd, domains)?)
                .ok_or_else(|| RustGenError::new("Inductive cardinality overflow"))?;
        }
        total = total
            .checked_add(acc)
            .ok_or_else(|| RustGenError::new("Inductive cardinality overflow"))?;
    }
    Ok(total)
}
