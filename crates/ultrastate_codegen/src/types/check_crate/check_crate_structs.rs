// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{RecordType, SeqType, UnionType};

use super::CheckCrate;
use super::check_crate_sizes::sequences;
use super::check_crate_values::{Enumerable, field_values, variant_fields};
use crate::utils::names::snake;
use crate::utils::wrap::item_doc;
use crate::{IntRange, IntStorage, RustType, SetElement, TypeField, TypeVariant};

/// The most combinations of candidate field values the check crate passes to a struct's
/// `try_new`: 2^22.
pub(super) const CANDIDATES: u128 = 1 << 22;

impl CheckCrate<'_> {
    /// Each field of a struct of `fields`, typed `record` if a definition names it, by
    /// position, with an expression that yields its candidate values and their number: every
    /// value of the field's TLA+ set, or of its Rust type for a struct no definition names, and
    /// for an integer every integer of the model and one beyond either end, for a Boolean both.
    /// `None` when a field holds a value the check crate cannot build.
    pub(super) fn struct_candidates(
        &self,
        fields: &[TypeField],
        record: Option<&RecordType>,
        enumerable: &Enumerable,
    ) -> Option<Vec<(String, u128)>> {
        fields
            .iter()
            .map(|f| match (f.ty(), record) {
                (RustType::Int(_), _) => self.probe_ints(),
                (RustType::Bool, _) => Some(("[false, true]".to_owned(), 2)),
                (ty, Some(record)) => field_values(record.field(f.name())?.ty(), ty, enumerable),
                (ty, None) => self.rust_values(ty, enumerable, "super::"),
            })
            .collect()
    }

    /// The number of combinations of the candidate field values of a struct of `fields`, typed
    /// `record` if a definition names it; `None` when a field holds a value the check crate
    /// cannot build.
    pub(super) fn combinations(
        &self,
        fields: &[TypeField],
        record: Option<&RecordType>,
        enumerable: &Enumerable,
    ) -> Option<u128> {
        self.struct_candidates(fields, record, enumerable)?
            .iter()
            .try_fold(1_u128, |all, (_, n)| all.checked_mul(*n))
    }

    /// The candidate items of a sequence struct of `element`, which holds the sequences of
    /// `held`, and the number of candidate sequences, of at most one item more than their
    /// capacity: every value of their elements, for an integer every integer of the model and
    /// one beyond either end, for a Boolean both. `None` for an element the check crate cannot
    /// build.
    pub(super) fn seq_candidates(
        &self,
        element: &RustType,
        held: &SeqType,
        enumerable: &Enumerable,
    ) -> Option<(String, u128)> {
        let (items, n) = match element {
            RustType::Int(_) => self.probe_ints()?,
            RustType::Bool => ("[false, true]".to_owned(), 2),
            RustType::Enum(_)
            | RustType::Bits(_)
            | RustType::Array(..)
            | RustType::Struct(..)
            | RustType::Union(..)
            | RustType::Opt(_)
            | RustType::Seq(..)
            | RustType::Subset(..)
            | RustType::Unknown => field_values(held.element(), element, enumerable)?,
        };
        Some((items, sequences(n, held.capacity().checked_add(1)?)?))
    }

    /// Each field of the variant `v` of `union`, by position, as an expression that yields its
    /// candidate values: every value of the field's TLA+ set, and for an integer every integer
    /// of the model and one beyond either end while the variant's candidates number at most
    /// [`CANDIDATES`]. `None` when a field holds a value the check crate cannot build.
    pub(super) fn variant_candidates(
        &self,
        v: &TypeVariant,
        union: &UnionType,
        enumerable: &Enumerable,
    ) -> Option<Vec<String>> {
        let exact = variant_fields(v, union, enumerable)?;
        let probe = self.probe_ints();
        let mut wide = Vec::new();
        let mut count = 1_u128;
        for (f, typed) in v.fields().iter().zip(&exact) {
            let (values, n) = match (f.ty(), &probe) {
                (RustType::Int(_), Some(ints)) => ints.clone(),
                _ => typed.clone(),
            };
            count = count.checked_mul(n)?;
            wide.push(values);
        }
        if count <= CANDIDATES {
            Some(wide)
        } else {
            Some(exact.into_iter().map(|(values, _)| values).collect())
        }
    }

    /// Every integer of the model and one beyond either end, as a range of integers as
    /// the core computes them, and their
    /// number.
    fn probe_ints(&self) -> Option<(String, u128)> {
        let range = self.generated.int_range();
        let (mut lo, mut hi) = (range.lo().checked_sub(1)?, range.hi().checked_add(1)?);
        if self.generated.integers() == IntStorage::Signed {
            (lo, hi) = (lo.max(i64::from(i32::MIN)), hi.min(i64::from(i32::MAX)));
        }
        Some((format!("{lo}..={hi}"), u128::try_from(hi - lo + 1).ok()?))
    }
}

/// The body of the file of the struct `name`, of the fields `candidates` yields: `values()`,
/// each value `try_new` accepts of the combinations of candidates.
pub(super) fn struct_values(name: &str, candidates: &[(String, u128)]) -> String {
    let args: Vec<String> = (0..candidates.len()).map(|i| format!("x{i}")).collect();
    let mut body = format!(
        "{}all.extend({name}::try_new({}));\n",
        "    ".repeat(candidates.len() + 1),
        args.join(", ")
    );
    for (i, (values, _)) in candidates.iter().enumerate().rev() {
        let pad = "    ".repeat(i + 1);
        body = format!("{pad}for x{i} in {values} {{\n{body}{pad}}}\n");
    }
    let doc = item_doc(&format!(
        "Every value of `{name}`: those `try_new` accepts among the combinations of candidate \
         field values, each field's values with every integer of the model and one beyond either \
         end for an integer and both Booleans for a Boolean."
    ));
    format!(
        "{doc}pub(super) fn values() -> Vec<{name}> {{\n    let mut all = Vec::new();\n{body}    \
         all\n}}\n"
    )
}

/// The body of the file of the sequence struct `name` of at most `capacity` items: `values()`,
/// each sequence `try_from_items` builds of at most one item more of the candidates `items`.
pub(super) fn seq_values(name: &str, items: &str, capacity: usize) -> String {
    let most = capacity.saturating_add(1);
    let doc = item_doc(&format!(
        "Every value of `{name}`: each sequence `try_from_items` builds of at most {most} items, \
         one more than it holds."
    ));
    format!(
        "{doc}pub(super) fn values() -> Vec<{name}> {{\n    sequences({items}, {most})\n        \
         .into_iter()\n        .filter_map({name}::try_from_items)\n        .collect()\n}}\n"
    )
}

/// The body of the file of the bitset struct `name` of the subsets of `element`: `values()`,
/// each set `try_from_elements` builds of a subset of the elements, with a tuple outside them
/// for a product of ranges; `None` for a union the check crate does not enumerate.
pub(super) fn bitset_values(
    name: &str,
    element: &SetElement,
    enumerable: &Enumerable,
) -> Option<String> {
    let (elements, what) = match element {
        SetElement::Union(union) => {
            if !enumerable.contains_key(union) {
                return None;
            }
            (
                format!("    let elements = super::{}::values();\n", snake(union)),
                "its elements",
            )
        }
        SetElement::Tuple(ranges) => (tuples(ranges)?, "its elements and of a tuple outside them"),
    };
    let doc = item_doc(&format!(
        "Every value of `{name}`: each set `try_from_elements` builds of a subset of {what}."
    ));
    Some(format!(
        "{doc}pub(super) fn values() -> Vec<{name}> {{\n{elements}    sets(&elements, \
         {name}::try_from_elements)\n}}\n"
    ))
}

/// The statements that bind `elements` to every tuple of `ranges`, then one whose first item
/// lies below its range.
fn tuples(ranges: &[IntRange]) -> Option<String> {
    let args: Vec<String> = (0..ranges.len()).map(|i| format!("x{i}")).collect();
    let mut body = format!(
        "{}elements.push(({}));\n",
        "    ".repeat(ranges.len() + 1),
        args.join(", ")
    );
    for (i, range) in ranges.iter().enumerate().rev() {
        let pad = "    ".repeat(i + 1);
        body = format!(
            "{pad}for x{i} in {}..={} {{\n{body}{pad}}}\n",
            range.lo(),
            range.hi()
        );
    }
    let outside: Vec<String> = ranges
        .iter()
        .enumerate()
        .map(|(i, r)| {
            if i == 0 {
                r.lo().checked_sub(1).map(|lo| lo.to_string())
            } else {
                Some(r.lo().to_string())
            }
        })
        .collect::<Option<_>>()?;
    Some(format!(
        "    let mut elements = Vec::new();\n{body}    elements.push(({}));\n",
        outside.join(", ")
    ))
}
