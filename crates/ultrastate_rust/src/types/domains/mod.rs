// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod conjunct_forall;
mod conjunct_match;
mod conjunct_rewrite;
mod conjuncts;
mod eval;
mod names;
mod out_len;
mod sizing;
mod widths;

use std::collections::BTreeMap;

use crate::{CoreList, CoreShape, PrintedSpec, RustGenError};

pub use names::{to_pascal_case, to_snake_case, RustNames};

pub(super) type NamedFields = Vec<(String, FieldDomain)>;
pub(super) type VariantDomains = Vec<(String, NamedFields)>;

/// Narrowest signed Rust integer type covering all `Z` domains in a core.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntWidth {
    /// `i8` (`-128..=127`).
    I8,
    /// `i16` (`-32768..=32767`).
    I16,
    /// `i32` (`-2^31..=2^31-1`).
    I32,
}

impl IntWidth {
    /// Rust type keyword (`"i8"`, `"i16"`, or `"i32"`).
    #[must_use]
    pub const fn as_rust(self) -> &'static str {
        match self {
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
        }
    }
}

/// Bit width of a `Set` type representing subsets of `lo..=hi`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetWidth {
    /// `u8` (1..=8 members).
    U8,
    /// `u16` (9..=16 members).
    U16,
    /// `u32` (17..=32 members).
    U32,
    /// `u64` (33..=64 members).
    U64,
}

impl SetWidth {
    /// Rust unsigned integer type keyword.
    #[must_use]
    pub const fn as_rust(self) -> &'static str {
        match self {
            Self::U8 => "u8",
            Self::U16 => "u16",
            Self::U32 => "u32",
            Self::U64 => "u64",
        }
    }
}

/// Domain of one field or constructor argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldDomain {
    /// `lo <= x <= hi`, optionally extended with one sentinel `extra` (`\/ x = c`).
    IntRange {
        /// Inclusive lower bound.
        lo: i64,
        /// Inclusive upper bound.
        hi: i64,
        /// Optional sentinel outside `lo..=hi`.
        extra: Option<i64>,
    },
    /// Boolean value (`false` or `true`).
    Bool,
    /// Fieldless enum inductive.
    Enum(String),
    /// Nested record type (by short Rocq name).
    Record(String),
    /// Payload inductive type (by short Rocq name).
    Inductive(String),
    /// Finite function `lo..=hi -> value`.
    Fun {
        /// Inclusive lower bound of index.
        lo: i64,
        /// Inclusive upper bound of index.
        hi: i64,
        /// Codomain of values.
        value: Box<FieldDomain>,
    },
    /// Bit set over `lo..=hi` (width `hi - lo + 1 <= 64`).
    Set {
        /// Inclusive lower bound.
        lo: i64,
        /// Inclusive upper bound.
        hi: i64,
    },
    /// Two-dimensional bit-set array `(outer_lo..=outer_hi) -> Set(inner_lo..=inner_hi)`.
    Set2D {
        /// Outer lower bound.
        outer_lo: i64,
        /// Outer upper bound.
        outer_hi: i64,
        /// Inner lower bound.
        inner_lo: i64,
        /// Inner upper bound.
        inner_hi: i64,
    },
    /// Bounded sequence of at most `max_len` elements of `elem`.
    Seq {
        /// Maximum sequence length.
        max_len: usize,
        /// Element domain.
        elem: Box<FieldDomain>,
    },
    /// Table encoding values on `lo..=hi`.
    Table {
        /// Inclusive lower bound.
        lo: i64,
        /// Inclusive upper bound.
        hi: i64,
        /// Element domain.
        elem: Box<FieldDomain>,
    },
    /// Record that may be absent when `flag == false` (equal to `absent_const` then).
    OptRecord {
        /// Name of the boolean presence flag field.
        flag: String,
        /// Record short name.
        record: String,
        /// Absent constant identifier (short `Proof.Spec.` name).
        absent_const: String,
    },
}

impl FieldDomain {
    /// Whether this domain has at least two distinct values (used by `cover1`/`cover2` sizing).
    #[must_use]
    pub fn has_at_least_two_values(&self, domains: &CoreDomains) -> bool {
        match self {
            Self::IntRange { lo, hi, extra } => {
                let range_len = hi.saturating_sub(*lo).saturating_add(1).max(0);
                let total = range_len + i64::from(extra.is_some_and(|c| c < *lo || c > *hi));
                total >= 2
            }
            Self::Bool => true,
            Self::Enum(name) => domains
                .enum_variants
                .get(name)
                .is_some_and(|vars| vars.len() >= 2),
            Self::Set { lo, hi } => hi >= lo,
            Self::Set2D {
                outer_lo,
                outer_hi,
                inner_lo,
                inner_hi,
            } => outer_hi >= outer_lo && inner_hi >= inner_lo,
            Self::Fun { lo, hi, value } => hi >= lo && value.has_at_least_two_values(domains),
            Self::Seq { max_len, .. } => *max_len >= 1,
            Self::Table { lo, hi, elem } => hi >= lo && elem.has_at_least_two_values(domains),
            Self::Record(name) | Self::OptRecord { record: name, .. } => {
                domains.record_fields.get(name).is_some_and(|fields| {
                    fields
                        .iter()
                        .any(|(_, d)| d.has_at_least_two_values(domains))
                })
            }
            Self::Inductive(name) => domains.inductive_variants.get(name).is_some_and(|vars| {
                vars.len() >= 2
                    || vars
                        .iter()
                        .any(|(_, ps)| ps.iter().any(|(_, d)| d.has_at_least_two_values(domains)))
            }),
        }
    }
}

/// Complete resolved domains, integer/set widths, `out` bound, and 1:1 Rust naming table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreDomains {
    const_ints: BTreeMap<String, i64>,
    const_bools: BTreeMap<String, bool>,
    record_fields: BTreeMap<String, NamedFields>,
    opt_records: BTreeMap<String, FieldDomain>,
    enum_variants: BTreeMap<String, Vec<String>>,
    inductive_variants: BTreeMap<String, VariantDomains>,
    event_domains: BTreeMap<String, NamedFields>,
    int_width: IntWidth,
    set_width: Option<SetWidth>,
    max_out_len: usize,
    init_param_domain: Option<FieldDomain>,
    names: RustNames,
}

impl CoreDomains {
    /// Analyzes domains, widths, `out` upper bound, `InitNode` parameter domain, and 1:1 Rust
    /// names for a validated specification and `core.txt` instance.
    ///
    /// # Errors
    /// Returns [`RustGenError`] for unsized fields, duplicate domains, unrecognized conjuncts,
    /// constants past `i32`, `Set` width > 64, or name collisions/keywords.
    pub fn analyze(
        spec: &PrintedSpec,
        shape: &CoreShape,
        core_list: &CoreList,
    ) -> Result<Self, RustGenError> {
        sizing::build_domains(spec, shape, core_list)
    }

    /// Evaluated integer constants from `Constants`.
    #[must_use]
    pub const fn const_ints(&self) -> &BTreeMap<String, i64> {
        &self.const_ints
    }

    /// Evaluated boolean constants from `Constants`.
    #[must_use]
    pub const fn const_bools(&self) -> &BTreeMap<String, bool> {
        &self.const_bools
    }

    /// Fields and domains of a record type by short Rocq name.
    #[must_use]
    pub fn record_fields(&self, name: &str) -> Option<&[(String, FieldDomain)]> {
        self.record_fields.get(name).map(Vec::as_slice)
    }

    /// All analyzed records.
    #[must_use]
    pub const fn all_records(&self) -> &BTreeMap<String, Vec<(String, FieldDomain)>> {
        &self.record_fields
    }

    /// Optional-record marker (`flag`, `record`, `absent_const`) for a record whose predicate
    /// uses form 8.
    #[must_use]
    pub fn opt_record(&self, name: &str) -> Option<&FieldDomain> {
        self.opt_records.get(name)
    }

    /// Fieldless enum variants by short Rocq name.
    #[must_use]
    pub const fn all_enums(&self) -> &BTreeMap<String, Vec<String>> {
        &self.enum_variants
    }

    /// Payload inductive variants and argument domains by short Rocq name.
    #[must_use]
    pub const fn all_inductives(&self) -> &BTreeMap<String, VariantDomains> {
        &self.inductive_variants
    }

    /// Argument domains for each `Event` constructor name.
    #[must_use]
    pub fn event_args(&self, ctor: &str) -> Option<&[(String, FieldDomain)]> {
        self.event_domains.get(ctor).map(Vec::as_slice)
    }

    /// Names of all `Event` constructors whose argument domains were analyzed.
    pub fn event_arg_names(&self) -> impl Iterator<Item = &str> {
        self.event_domains.keys().map(String::as_str)
    }

    /// Narrowest signed integer type for stored fields.
    #[must_use]
    pub const fn int_width(&self) -> IntWidth {
        self.int_width
    }

    /// Widest `Set` representation needed, if any field/event uses a set.
    #[must_use]
    pub const fn set_width(&self) -> Option<SetWidth> {
        self.set_width
    }

    /// Inferred upper bound on `NodeOut.out` length (`Option<T>` when `<= 1`).
    #[must_use]
    pub const fn max_out_len(&self) -> usize {
        self.max_out_len
    }

    /// Inferred domain for 1-parameter `InitNode (p : Z)`.
    #[must_use]
    pub const fn init_param_domain(&self) -> Option<&FieldDomain> {
        self.init_param_domain.as_ref()
    }

    /// 1:1 Rocq↔Rust naming map.
    #[must_use]
    pub const fn names(&self) -> &RustNames {
        &self.names
    }
}
