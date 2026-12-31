// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! 1:1 Rocq↔Rust camelCase/snake_case naming table refusing collisions and Rust keywords.

use std::collections::{BTreeMap, BTreeSet};

use crate::{CoreShape, PrintedDef, PrintedSpec, RustGenError};

const RUST_KEYWORDS: [&str; 53] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "try", "typeof", "unsized", "virtual", "yield", "gen", "r#type",
];

/// Bijective mapping between Rocq identifiers and Rust identifiers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RustNames {
    field_to_rust: BTreeMap<(String, String), String>,
    field_to_rocq: BTreeMap<(String, String), String>,
    variant_arg_to_rust: BTreeMap<(String, String, String), String>,
    variant_arg_to_rocq: BTreeMap<(String, String, String), String>,
    variant_to_rust: BTreeMap<(String, String), String>,
    variant_to_rocq: BTreeMap<(String, String), String>,
}

impl RustNames {
    /// Builds and validates the naming table for all records, inductives, and `Event` variants.
    pub(super) fn build(spec: &PrintedSpec, _shape: &CoreShape) -> Result<Self, RustGenError> {
        let mut field_to_rust = BTreeMap::new();
        let mut field_to_rocq = BTreeMap::new();
        let mut variant_arg_to_rust = BTreeMap::new();
        let mut variant_arg_to_rocq = BTreeMap::new();
        let mut variant_to_rust = BTreeMap::new();
        let mut variant_to_rocq = BTreeMap::new();

        for (type_name, def) in spec.iter() {
            match def {
                PrintedDef::Record(record) => {
                    let mut used = BTreeSet::new();
                    for field in record.fields() {
                        let rust = to_snake_case(field.name());
                        validate_rust_ident(type_name, field.name(), &rust, &mut used)?;
                        let _a = field_to_rust.insert(
                            (type_name.to_owned(), field.name().to_owned()),
                            rust.clone(),
                        );
                        let _b = field_to_rocq
                            .insert((type_name.to_owned(), rust), field.name().to_owned());
                    }
                }
                PrintedDef::Inductive(ind) => {
                    let mut used_vars = BTreeSet::new();
                    for variant in ind.variants() {
                        let rust_v = to_pascal_case(variant.name());
                        validate_rust_ident(type_name, variant.name(), &rust_v, &mut used_vars)?;
                        let _a = variant_to_rust.insert(
                            (type_name.to_owned(), variant.name().to_owned()),
                            rust_v.clone(),
                        );
                        let _b = variant_to_rocq
                            .insert((type_name.to_owned(), rust_v), variant.name().to_owned());
                        let mut used_args = BTreeSet::new();
                        for param in variant.params() {
                            let rust_a = to_snake_case(param.name());
                            validate_rust_ident(
                                variant.name(),
                                param.name(),
                                &rust_a,
                                &mut used_args,
                            )?;
                            let _c = variant_arg_to_rust.insert(
                                (
                                    type_name.to_owned(),
                                    variant.name().to_owned(),
                                    param.name().to_owned(),
                                ),
                                rust_a.clone(),
                            );
                            let _d = variant_arg_to_rocq.insert(
                                (type_name.to_owned(), variant.name().to_owned(), rust_a),
                                param.name().to_owned(),
                            );
                        }
                    }
                }
                PrintedDef::Definition { .. } => {}
            }
        }
        Ok(Self {
            field_to_rust,
            field_to_rocq,
            variant_arg_to_rust,
            variant_arg_to_rocq,
            variant_to_rust,
            variant_to_rocq,
        })
    }

    /// Rust field name for record `(record, rocq_name)`.
    #[must_use]
    pub fn rust_field(&self, owner: &str, rocq: &str) -> String {
        self.field_to_rust
            .get(&(owner.to_owned(), rocq.to_owned()))
            .cloned()
            .unwrap_or_else(|| to_snake_case(rocq))
    }

    /// Rocq field name for record `(record, rust_name)`.
    #[must_use]
    pub fn rocq_field(&self, owner: &str, rust: &str) -> Option<&str> {
        self.field_to_rocq
            .get(&(owner.to_owned(), rust.to_owned()))
            .map(String::as_str)
    }

    /// Rust argument name for inductive variant `(inductive, variant, rocq_arg)`.
    #[must_use]
    pub fn rust_variant_arg(&self, inductive: &str, variant: &str, rocq: &str) -> String {
        self.variant_arg_to_rust
            .get(&(inductive.to_owned(), variant.to_owned(), rocq.to_owned()))
            .cloned()
            .unwrap_or_else(|| to_snake_case(rocq))
    }

    /// Rocq argument name for inductive variant `(inductive, variant, rust_arg)`.
    #[must_use]
    pub fn rocq_variant_arg(&self, inductive: &str, variant: &str, rust: &str) -> Option<&str> {
        self.variant_arg_to_rocq
            .get(&(inductive.to_owned(), variant.to_owned(), rust.to_owned()))
            .map(String::as_str)
    }

    /// Rust enum variant name for `(inductive, rocq_variant)`.
    #[must_use]
    pub fn rust_variant(&self, inductive: &str, rocq: &str) -> String {
        self.variant_to_rust
            .get(&(inductive.to_owned(), rocq.to_owned()))
            .cloned()
            .unwrap_or_else(|| to_pascal_case(rocq))
    }

    /// Rocq enum variant name for `(inductive, rust_variant)`.
    #[must_use]
    pub fn rocq_variant(&self, inductive: &str, rust: &str) -> Option<&str> {
        self.variant_to_rocq
            .get(&(inductive.to_owned(), rust.to_owned()))
            .map(String::as_str)
    }
}

fn validate_rust_ident(
    owner: &str,
    rocq: &str,
    rust: &str,
    used: &mut BTreeSet<String>,
) -> Result<(), RustGenError> {
    let valid_chars = !rust.is_empty()
        && rust != "_"
        && rust.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !rust.chars().next().is_some_and(|c| c.is_ascii_digit());
    if !valid_chars {
        return Err(RustGenError::at(
            owner,
            format!("identifier `{rocq}` is not a valid Rust identifier (`{rust}`)"),
        ));
    }
    if RUST_KEYWORDS.contains(&rust) {
        return Err(RustGenError::at(
            owner,
            format!("identifier `{rocq}` maps to Rust keyword `{rust}`"),
        ));
    }
    if !used.insert(rust.to_owned()) {
        return Err(RustGenError::at(
            owner,
            format!("identifier `{rocq}` collides as Rust name `{rust}`"),
        ));
    }
    Ok(())
}

/// Converts a Rocq camelCase/mixed identifier to Rust `snake_case`.
#[must_use]
pub fn to_snake_case(name: &str) -> String {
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

/// Converts a Rocq constructor identifier to Rust `PascalCase`.
#[must_use]
pub fn to_pascal_case(name: &str) -> String {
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
