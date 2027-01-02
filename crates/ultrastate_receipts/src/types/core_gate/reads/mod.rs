// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Library-only `ultrastate_reads` verification, `#![forbid(unsafe_code)]` enforcement, and 1:1
//! Rocq <-> Rust identifier mapping for `CoreGate`.

mod scan_mod;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ultrastate_reads::CoreSource;

use super::plan::ArmContract;
use super::printed_core::{CoreField, CoreVariant, PrintedCoreSpec};
use scan_mod::collect_library_sources;

const RUST_KEYWORDS: [&str; 53] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "try", "typeof", "unsized", "virtual", "yield", "gen", "r#type",
];

/// Bijective Rocq <-> Rust mapping for `Node` fields and `Event` variants, refusing collisions.
#[derive(Clone, Debug, PartialEq, Eq)]
struct RustNameMap {
    field_to_rocq: BTreeMap<String, String>,
    variant_to_rocq: BTreeMap<String, String>,
}

impl RustNameMap {
    fn build(node_fields: &[CoreField], event_variants: &[CoreVariant]) -> Result<Self, String> {
        let mut field_to_rocq = BTreeMap::new();
        for field in node_fields {
            let rust = to_snake_case(field.name());
            validate_rust_ident("Node", field.name(), &rust)?;
            if let Some(prev) = field_to_rocq.insert(rust.clone(), field.name().to_owned()) {
                return Err(format!(
                    "Node fields `{prev}` and `{}` collide as Rust name `{rust}`",
                    field.name()
                ));
            }
        }
        let mut variant_to_rocq = BTreeMap::new();
        for variant in event_variants {
            let rust = to_pascal_case(variant.name());
            validate_rust_ident("Event", variant.name(), &rust)?;
            if let Some(prev) = variant_to_rocq.insert(rust.clone(), variant.name().to_owned()) {
                return Err(format!(
                    "Event variants `{prev}` and `{}` collide as Rust name `{rust}`",
                    variant.name()
                ));
            }
        }
        Ok(Self {
            field_to_rocq,
            variant_to_rocq,
        })
    }

    fn rocq_field(&self, rust: &str) -> Option<&str> {
        self.field_to_rocq.get(rust).map(String::as_str)
    }

    fn rocq_variant(&self, rust: &str) -> Option<&str> {
        self.variant_to_rocq.get(rust).map(String::as_str)
    }
}

/// Converts a Rocq camelCase/mixed identifier to Rust `snake_case` (matching `ultrastate_rust`).
fn to_snake_case(name: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (idx, &ch) in chars.iter().enumerate() {
        if ch.is_ascii_uppercase() {
            if idx > 0 {
                let prev = chars[idx - 1];
                let next_lower = chars.get(idx + 1).is_some_and(char::is_ascii_lowercase);
                if (prev.is_ascii_lowercase()
                    || prev.is_ascii_digit()
                    || (prev.is_ascii_uppercase() && next_lower))
                    && !out.ends_with('_')
                {
                    out.push('_');
                }
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Converts a Rocq constructor identifier to Rust `PascalCase` (matching `ultrastate_rust`).
fn to_pascal_case(name: &str) -> String {
    let mut out = String::new();
    let mut cap = true;
    for ch in name.chars() {
        if ch == '_' {
            cap = true;
            continue;
        }
        if cap {
            out.push(ch.to_ascii_uppercase());
            cap = false;
        } else {
            out.push(ch);
        }
    }
    if out.is_empty() {
        name.to_owned()
    } else {
        out
    }
}

/// Verifies `#![forbid(unsafe_code)]`, 1:1 `Node` fields and `Event` arms, no whole-node reads,
/// and `rust_reads(Arm) ⊆ Step_reads_<Arm>` for every arm using `ultrastate_reads`.
pub(crate) fn verify_core_reads(
    crate_folder: &Path,
    spec: &PrintedCoreSpec,
    contracts: &BTreeMap<String, ArmContract>,
) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let files = collect_library_sources(crate_folder)?;
    if files.iter().any(|(path, _)| path.starts_with("src/bin/")) {
        return Err("internal error: `src/bin/` passed to CoreSource::parse".to_owned());
    }
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let source = CoreSource::parse(&borrowed).map_err(|err| err.to_string())?;
    if !source.forbids_unsafe() {
        return Err("src/lib.rs is missing `#![forbid(unsafe_code)]`".to_owned());
    }
    let names = RustNameMap::build(spec.node_fields(), spec.event_variants())?;
    check_node_fields(&source, spec, &names)?;
    check_arms(&source, spec, &names, contracts)
}

fn check_node_fields(
    source: &CoreSource,
    spec: &PrintedCoreSpec,
    names: &RustNameMap,
) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for rust_field in source.fields() {
        let rocq_field = names
            .rocq_field(rust_field)
            .ok_or_else(|| format!("unmapped Rust Node field `{rust_field}`"))?;
        let _ins = seen.insert(rocq_field.to_owned());
    }
    for field in spec.node_fields() {
        if !seen.contains(field.name()) {
            return Err(format!("Rust `Node` is missing field `{}`", field.name()));
        }
    }
    Ok(())
}

fn check_arms(
    source: &CoreSource,
    spec: &PrintedCoreSpec,
    names: &RustNameMap,
    contracts: &BTreeMap<String, ArmContract>,
) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let rust_arms = source.arm_reads().map_err(|err| err.to_string())?;
    let mut by_rocq_arm = BTreeMap::new();
    for arm in rust_arms {
        let rocq_arm = names
            .rocq_variant(arm.tag())
            .ok_or_else(|| format!("unmapped Rust Event variant `{}`", arm.tag()))?;
        if let Some(why) = arm.whole() {
            return Err(format!("arm `{rocq_arm}` reads the whole node: {why}"));
        }
        let contract = contracts
            .get(rocq_arm)
            .ok_or_else(|| format!("missing Step_reads contract for arm `{rocq_arm}`"))?;
        let mut mapped_reads = BTreeSet::new();
        for rust_field in arm.fields() {
            let rocq_field = names.rocq_field(rust_field).ok_or_else(|| {
                format!("arm `{rocq_arm}` reads unmapped Node field `{rust_field}`")
            })?;
            if !contract.reads().contains(rocq_field) {
                return Err(format!(
                    "arm `{rocq_arm}` reads `{rocq_field}`, which is outside Step_reads_{rocq_arm}"
                ));
            }
            let _ins = mapped_reads.insert(rocq_field.to_owned());
        }
        if by_rocq_arm
            .insert(rocq_arm.to_owned(), mapped_reads)
            .is_some()
        {
            return Err(format!("duplicate Rust `step` arm `{rocq_arm}`"));
        }
    }
    for variant in spec.event_variants() {
        if !by_rocq_arm.contains_key(variant.name()) {
            return Err(format!("Rust `step` is missing arm `{}`", variant.name()));
        }
    }
    Ok(by_rocq_arm)
}

fn validate_rust_ident(owner: &str, rocq: &str, rust: &str) -> Result<(), String> {
    let valid = !rust.is_empty()
        && rust != "_"
        && rust.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !rust.chars().next().is_some_and(|c| c.is_ascii_digit());
    if !valid {
        return Err(format!(
            "{owner} identifier `{rocq}` is not a valid Rust identifier (`{rust}`)"
        ));
    }
    if RUST_KEYWORDS.contains(&rust) {
        return Err(format!(
            "{owner} identifier `{rocq}` maps to Rust keyword `{rust}`"
        ));
    }
    Ok(())
}
